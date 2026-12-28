//! # Build::Contract::Fact::Legacy: Whether the legacy store path is explicitly enabled (`LAND_STORE_LEGACY=1`).

/// Whether the legacy store path is explicitly enabled (`LAND_STORE_LEGACY=1`).
/// R17: by default the build reads the generated trees only; the store stays
/// read-only/legacy unless this is set.
pub fn Fn() -> bool {

	std::env::var("LAND_STORE_LEGACY").is_ok_and(|Value| Value == "1")
}

use std::path::Path;

use self::Fn as Legacy;

use crate::Build::Contract::Fact::Read::Fn as Read;
