//! Textos del panel de red: título, estado de la red real, línea de VPN
//! si la hay y fila de ajustes. Vive aparte para que `view.rs` no crezca.

use dokka_scene::{Rect, Text, TextAlign};
use dokka_theme::{Theme, network_language as measures, tray_glass as glass};

use super::{NetworkPanelData, NetworkType};

/// Geometría que pinta `view.rs`, ya calculada con o sin línea de VPN.
pub(crate) struct PanelGeometry {
    pub title: Rect,
    pub status: Rect,
    pub vpn: Option<Rect>,
    pub settings: Rect,
    pub circle: Rect,
}

/// Título, estado, VPN si la hay y ajustes. Sin VPN como antes: cuatro
/// textos; con VPN uno más.
pub(crate) fn panel_texts(
    theme: &Theme,
    geo: &PanelGeometry,
    data: &NetworkPanelData,
) -> Vec<Text> {
    let mut out = vec![
        Text {
            x: geo.title.x + glass::ROW_MARGIN + glass::ROW_INSET,
            center_y: geo.title.y + geo.title.height / 2.0,
            content: measures::NETWORK_TITLE.to_owned(),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: geo.circle.x + geo.circle.width + measures::ICON_GAP,
            center_y: geo.status.y + geo.status.height / 2.0 - 11.0,
            content: kind_label(data.kind, data.has_vpn()),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: geo.circle.x + geo.circle.width + measures::ICON_GAP,
            center_y: geo.status.y + geo.status.height / 2.0 + 11.0,
            content: display_name(data.name, data.kind, data.has_internet),
            size: measures::SUBTITLE_SIZE,
            is_bold: false,
            color: theme.tray.secondary,
            align: TextAlign::Left,
        },
    ];
    if let (Some(row), Some(vpn)) = (geo.vpn, data.vpn_name()) {
        out.push(Text {
            x: geo.circle.x + geo.circle.width + measures::ICON_GAP,
            center_y: row.y + row.height / 2.0,
            content: vpn_line(vpn),
            size: measures::SUBTITLE_SIZE,
            is_bold: false,
            color: theme.tray.secondary,
            align: TextAlign::Left,
        });
    }
    out.push(Text {
        x: geo.settings.x + glass::ROW_INSET,
        center_y: geo.settings.y + geo.settings.height / 2.0,
        content: measures::NETWORK_SETTINGS_LABEL.to_owned(),
        size: measures::TITLE_SIZE,
        is_bold: false,
        color: theme.tray.text,
        align: TextAlign::Left,
    });
    out
}

/// Tipo de conexión como título de la fila (Cable/Wi-Fi).
/// Con VPN y sin red real reconocible, el título es "VPN".
fn kind_label(kind: NetworkType, has_vpn: bool) -> String {
    match kind {
        NetworkType::Offline => measures::TYPE_OFFLINE.to_owned(),
        NetworkType::Ethernet => measures::TYPE_ETHERNET.to_owned(),
        NetworkType::Wifi => measures::TYPE_WIFI.to_owned(),
        NetworkType::Other if has_vpn => measures::TYPE_VPN.to_owned(),
        NetworkType::Other => measures::TYPE_OTHER.to_owned(),
    }
}

/// "VPN · <nombre> · Conectada", con el nombre recortado como el resto.
fn vpn_line(vpn: &str) -> String {
    format!(
        "{} · {} · {}",
        measures::TYPE_VPN,
        short(vpn),
        measures::VPN_CONNECTED
    )
}

fn display_name(name: &str, kind: NetworkType, has_internet: bool) -> String {
    if kind == NetworkType::Offline || name.trim().is_empty() {
        return measures::OFFLINE_NAME.to_owned();
    }
    let short = short(name);
    if has_internet {
        short
    } else {
        format!("{short} · {}", measures::WITHOUT_INTERNET)
    }
}

fn short(name: &str) -> String {
    if name.chars().count() <= measures::MAX_NAME_CHARACTERS {
        return name.to_owned();
    }
    let kept: String = name
        .chars()
        .take(measures::MAX_NAME_CHARACTERS - 1)
        .collect();
    format!("{}…", kept.trim_end())
}
