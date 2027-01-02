//! # Tools::TauriSurface::Constant::Artifact::ProfilePermissionsDirectory: per-profile app permission files, discovered by Tauri's recursive `permissions/**/*` scan. They only define identifiers; nothing is granted until a capability references the profile-scoped identifier.
//!
//! ## Contract
//!
//! - `Const`: Per-profile app permission files, discovered by Tauri's recursive
//!   `permissions/**/*` scan. They only define identifiers; nothing is granted
//!   until a capability references the profile-scoped identifier.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Per-profile app permission files, discovered by Tauri's recursive
/// `permissions/**/*` scan. They only define identifiers; nothing is granted
/// until a capability references the profile-scoped identifier.
pub const Const: &str = "Element/Mountain/permissions/profiles";
