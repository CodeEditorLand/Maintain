//! # Tools::TauriSurface::Constant::Profile::AclEnvironment: opt-in build-driver environment flag (`=1`) that makes the Tauri config override inline the active profile's capability. Off by default.
//!
//! ## Contract
//!
//! - `Const`: Opt-in build-driver environment flag (`=1`) that makes the Tauri
//!   config override inline the active profile's capability. Off by default.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Opt-in build-driver environment flag (`=1`) that makes the Tauri config
/// override inline the active profile's capability. Off by default.
pub const Const: &str = Hosted::Environment::Typed::LAND_TAURI_PROFILE_ACL;
