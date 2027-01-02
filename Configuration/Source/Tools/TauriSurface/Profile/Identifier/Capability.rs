//! # Tools::TauriSurface::Profile::Identifier::Capability: capability identifier of one profile-exact capability.
//!
//! ## Contract
//!
//! - `Fn`: Capability identifier of one profile-exact capability.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Capability identifier of one profile-exact capability.
pub fn Fn(Profile: &str) -> String {
	format!("{PROFILE_CAPABILITY_PREFIX}{Profile}")
}

use crate::Tools::TauriSurface::Constant::Profile::CapabilityPrefix::Const as PROFILE_CAPABILITY_PREFIX;
