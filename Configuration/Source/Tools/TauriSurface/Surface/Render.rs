//! # Tools::TauriSurface::Surface::Render: artefact, capability JSON, permission TOML and Rust table renderers
//!
//! ## Contract
//!
//! - Schema index: declares the children `All`, `CapabilityJSON`,
//!   `PermissionsTOML`, `SecurityRust`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: artefact, capability JSON, permission TOML and Rust table
//! renderers.

pub mod All;

pub mod CapabilityJSON;

pub mod PermissionsTOML;

pub mod SecurityRust;
