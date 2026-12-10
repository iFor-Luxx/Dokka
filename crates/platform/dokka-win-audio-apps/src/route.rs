//! Salida elegida por app (persistente por proceso).
//!
//! Delega en `policy.rs` (clase sin documentar
//! `Windows.Media.Internal.AudioPolicyConfig`, vtabla en `vtable.rs`). Si la
//! activación falla, devuelve error sin llamar a nada: la pieza sigue siendo
//! apagable y Dokka no se cierra.

use dokka_contracts::ContractError;

/// La salida elegida por la app; `None` sigue la predeterminada.
pub(crate) fn output_of(pids: &[u32]) -> Option<String> {
    let _com = super::sessions::init_com();
    super::policy::PolicyFactory::activate()
        .ok()?
        .output_for_pids(pids)
}

/// Fija la salida de todos los pid de la app; `None` vuelve a la
/// predeterminada.
pub(crate) fn set_app_output(pids: &[u32], output: Option<&str>) -> Result<(), ContractError> {
    if pids.is_empty() {
        return Err(ContractError::NotFound);
    }
    let _com = super::sessions::init_com();
    let factory = super::policy::PolicyFactory::activate()?;
    if factory.set_for_pids(pids, output) == 0 {
        return Err(ContractError::Failed(
            "no se pudo fijar la salida por app desde Dokka".to_owned(),
        ));
    }
    Ok(())
}
