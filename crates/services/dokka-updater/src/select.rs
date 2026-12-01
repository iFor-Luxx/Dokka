//! Elige qué publicación se ofrece.

use dokka_model::{UpdateRelease, Version};

/// La mayor versión superior a la actual.
///
/// Si `include_test` es falso se ignoran las marcadas como `is_test`.
pub fn pick_update(
    current: Version,
    releases: &[UpdateRelease],
    include_test: bool,
) -> Option<UpdateRelease> {
    releases
        .iter()
        .filter(|release| release.version > current)
        .filter(|release| include_test || !release.is_test)
        .max_by_key(|release| release.version)
        .cloned()
}
