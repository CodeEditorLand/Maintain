//! # Codegen::Generator::Services::Constants: the Services generator path and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `ManifestPath` and `Target`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Services constants.

pub mod ManifestPath;

pub mod Producer;

pub mod RegistryRust;

pub mod RegistryTypeScript;

pub mod Target;
