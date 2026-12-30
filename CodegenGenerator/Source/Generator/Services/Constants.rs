//! # Codegen::Generator::Services::Constants: the Services generator path and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `ManifestPath`, `Target`,
//!   `RegistryTypeScript`, `RegistryTable` and `RegistryRust`; owns no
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

pub mod RegistryTable;

pub mod RegistryTypeScript;

pub mod Target;
