//! # Tools::TauriSurface::Profile::Identifier::Permission: app permission identifier of one profile-exact command aggregate.
//!
//! ## Contract
//!
//! - `Fn`: App permission identifier of one profile-exact command aggregate.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// App permission identifier of one profile-exact command aggregate.
pub fn Fn(Profile: &str) -> String {
	format!("{PROFILE_PERMISSION_PREFIX}{Profile}")
}

use crate::Tools::TauriSurface::Constant::Profile::PermissionPrefix::Const as PROFILE_PERMISSION_PREFIX;
