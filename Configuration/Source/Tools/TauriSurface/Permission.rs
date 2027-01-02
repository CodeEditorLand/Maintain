//! # Tools::TauriSurface::Permission: the vendored and app permission catalog, TOML parsing and capability permission validation
//!
//! ## Contract
//!
//! - Schema index: declares the children `Catalog`, `Classify`, `Parse`, `Row`,
//!   `TOMLFiles`, `Validate`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the vendored and app permission catalog, TOML parsing and
//! capability permission validation.

pub mod Catalog;

pub mod Classify;

pub mod Parse;

pub mod Row;

pub mod TOMLFiles;

pub mod Validate;
