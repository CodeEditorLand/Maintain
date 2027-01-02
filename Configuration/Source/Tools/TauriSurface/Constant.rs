//! # Tools::TauriSurface::Constant: authored input paths, generated artefact paths, profile prefixes and scan policy constants
//!
//! ## Contract
//!
//! - Schema index: declares the children `Artifact`, `Fact`, `Profile`, `Scan`,
//!   `Source`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: authored input paths, generated artefact paths, profile prefixes
//! and scan policy constants.

pub mod Artifact;

pub mod Fact;

pub mod Profile;

pub mod Scan;

pub mod Source;
