use dokka_contracts::{ContractError, NetworkStatus};
use dokka_model::{NetworkKind, NetworkState};
use windows::Networking::Connectivity::{
    ConnectionProfile, NetworkConnectivityLevel, NetworkInformation,
};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};

/// Conexión de red en uso según Windows.
///
/// Consulta síncrona y barata (`GetInternetConnectionProfile`): la isla la
/// llama cada pocos segundos sin bloquear la interfaz. Sin perfil hay
/// `Offline`, nombre vacío y sin internet, sin que sea error.
/// Con VPN (el perfil de internet es un túnel IANA 53 o 131), la red real
/// sale del primer perfil no túnel que sea Wi-Fi o Ethernet con internet;
/// `vpn` trae el nombre del túnel. Sin VPN no se enumeran perfiles.
#[derive(Debug, Default)]
pub struct SystemNetwork;

impl NetworkStatus for SystemNetwork {
    fn network(&self) -> Result<NetworkState, ContractError> {
        // SAFETY: prepara Windows Runtime para este hilo; si ya lo estaba,
        // el error se ignora como en el resto de `platform/`.
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        Ok(read_state())
    }
}

/// Perfil de internet actual o apagado si no hay ninguno.
fn read_state() -> NetworkState {
    let offline = NetworkState {
        kind: NetworkKind::Offline,
        name: String::new(),
        has_internet: false,
        vpn: None,
    };
    let Ok(profile) = NetworkInformation::GetInternetConnectionProfile() else {
        return offline;
    };
    if !is_tunnel(&profile) {
        return NetworkState {
            kind: classify(&profile),
            name: profile
                .ProfileName()
                .map(|name| name.to_string())
                .unwrap_or_default(),
            has_internet: profile
                .GetNetworkConnectivityLevel()
                .is_ok_and(|level| level == NetworkConnectivityLevel::InternetAccess),
            vpn: None,
        };
    }
    let vpn = profile
        .ProfileName()
        .map(|name| name.to_string())
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    if let Some(real) = first_physical() {
        return NetworkState {
            kind: real.0,
            name: real.1,
            has_internet: real.2,
            vpn,
        };
    }
    NetworkState {
        kind: classify(&profile),
        name: profile
            .ProfileName()
            .map(|name| name.to_string())
            .unwrap_or_default(),
        has_internet: profile
            .GetNetworkConnectivityLevel()
            .is_ok_and(|level| level == NetworkConnectivityLevel::InternetAccess),
        vpn,
    }
}

/// Primera red real: primer perfil no túnel que sea Wi-Fi o Ethernet con
/// acceso a internet. Solo se llama con VPN activa. Los perfiles que
/// fallan o no son Wi-Fi/Ethernet se saltan, no abortan la búsqueda.
fn first_physical() -> Option<(NetworkKind, String, bool)> {
    let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
    for index in 0..profiles.Size().ok()? {
        let Ok(candidate) = profiles.GetAt(index) else {
            continue;
        };
        if is_tunnel(&candidate) {
            continue;
        }
        let Some(kind) = physical_kind(&candidate) else {
            continue;
        };
        let online = candidate
            .GetNetworkConnectivityLevel()
            .is_ok_and(|level| level == NetworkConnectivityLevel::InternetAccess);
        if !online {
            continue;
        }
        let name = candidate
            .ProfileName()
            .map(|name| name.to_string())
            .unwrap_or_default();
        return Some((kind, name, true));
    }
    None
}

/// `true` si el adaptador es un túnel VPN (IANA 53 propVirtual o 131 tunnel).
fn is_tunnel(profile: &ConnectionProfile) -> bool {
    const IANA_PROP_VIRTUAL: u32 = 53;
    const IANA_TUNNEL: u32 = 131;
    profile
        .NetworkAdapter()
        .and_then(|adapter| adapter.IanaInterfaceType())
        .is_ok_and(|iana| iana == IANA_PROP_VIRTUAL || iana == IANA_TUNNEL)
}

/// Wi-Fi o Ethernet del perfil, o `None` si es otra cosa.
fn physical_kind(profile: &ConnectionProfile) -> Option<NetworkKind> {
    const IANA_ETHERNET: u32 = 6;
    const IANA_WIFI: u32 = 71;
    if profile.IsWlanConnectionProfile().unwrap_or(false) {
        return Some(NetworkKind::Wifi);
    }
    if let Ok(iana) = profile
        .NetworkAdapter()
        .and_then(|adapter| adapter.IanaInterfaceType())
    {
        if iana == IANA_WIFI {
            return Some(NetworkKind::Wifi);
        }
        if iana == IANA_ETHERNET {
            return Some(NetworkKind::Ethernet);
        }
    }
    None
}

/// Wifi si Windows lo dice o el adaptador es 802.11; cable si es Ethernet
/// (IANA 6); lo demás (móvil, VPN...) es `Other`.
fn classify(profile: &ConnectionProfile) -> NetworkKind {
    const IANA_ETHERNET: u32 = 6;
    const IANA_WIFI: u32 = 71;
    if profile.IsWlanConnectionProfile().unwrap_or(false) {
        return NetworkKind::Wifi;
    }
    if let Ok(adapter) = profile.NetworkAdapter()
        && let Ok(iana) = adapter.IanaInterfaceType()
    {
        if iana == IANA_WIFI {
            return NetworkKind::Wifi;
        }
        if iana == IANA_ETHERNET {
            return NetworkKind::Ethernet;
        }
    }
    NetworkKind::Other
}
