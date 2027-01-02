//! # Tools::TauriSurface::Profile::Render: profile-exact capability, permission TOML and Rust table renderers
//!
//! ## Contract
//!
//! - Schema index: declares the children `BuildCapability`, `PermissionTOML`,
//!   `SecurityRust`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile-exact capability, permission TOML and Rust table renderers.

pub mod BuildCapability;

pub mod PermissionTOML;

pub mod SecurityRust;
