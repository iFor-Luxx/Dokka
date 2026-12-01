//! Datos de las actualizaciones de Dokka.

use std::fmt;

/// Versión `mayor.menor.parche`; se compara en ese orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Acepta `0.0.3` o la etiqueta `v0.0.3`; con sufijo u otra forma, `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || parts.next()?.parse::<u32>().ok();
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
        };
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Una línea de las novedades, ya sin marcas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteLine {
    Heading(String),
    Text(String),
    Item(String),
}

/// Una publicación que se puede instalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRelease {
    pub version: Version,
    /// Versión de prueba (preliminar en GitHub).
    pub is_test: bool,
    /// Notas tal como se publicaron.
    pub body: String,
    /// Notas para mostrar; las prepara el servicio a partir de `body`.
    pub notes: Vec<NoteLine>,
    pub installer_url: String,
    pub signature_url: String,
    pub size_bytes: u64,
}

/// Por qué no se pudo buscar o actualizar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateFailure {
    Network,
    /// La descarga no pasó la comprobación de firma.
    Signature,
    /// El usuario rechazó el permiso de Windows.
    PermissionDenied,
    Other(String),
}

/// En qué punto está la actualización.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    /// Aún no se ha buscado.
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(UpdateRelease),
    Downloading {
        release: UpdateRelease,
        received: u64,
    },
    /// El instalador ya está en marcha y cerrará Dokka.
    Installing(UpdateRelease),
    Failed {
        failure: UpdateFailure,
        /// La que se intentaba instalar; `None` si falló la búsqueda.
        release: Option<UpdateRelease>,
    },
}

impl UpdateStatus {
    /// La publicación de la que se habla, si hay alguna.
    pub fn release(&self) -> Option<&UpdateRelease> {
        match self {
            Self::Available(release) | Self::Installing(release) => Some(release),
            Self::Downloading { release, .. } => Some(release),
            Self::Failed { release, .. } => release.as_ref(),
            Self::Idle | Self::Checking | Self::UpToDate => None,
        }
    }
}

/// Lo que la barra necesita para avisar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateNotice {
    pub version: Version,
    pub is_test: bool,
}
