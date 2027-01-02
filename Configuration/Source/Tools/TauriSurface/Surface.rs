//! # Tools::TauriSurface::Surface: capability documents, rendered artefacts and the typed Rust/TOML/JSON security tables
//!
//! ## Contract
//!
//! - Schema index: declares the children `Artifacts`, `Build`, `Capability`,
//!   `Csp`, `Render`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: capability documents, rendered artefacts and the typed
//! Rust/TOML/JSON security tables.

pub mod Artifacts;

pub mod Build;

pub mod Capability;

pub mod Csp;

pub mod Render;
