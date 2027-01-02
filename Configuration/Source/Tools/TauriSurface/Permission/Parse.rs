//! # Tools::TauriSurface::Permission::Parse: permission TOML and reference document parsers
//!
//! ## Contract
//!
//! - Schema index: declares the children `PermissionEntry`,
//!   `PermissionReference`, `PermissionsTOML`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: permission TOML and reference document parsers.

pub mod PermissionEntry;

pub mod PermissionReference;

pub mod PermissionsTOML;
