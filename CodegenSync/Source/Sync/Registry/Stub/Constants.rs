//! # CodegenSync::Sync::Registry::Stub::Constants: the channel stub mirror source, destination and template constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Destination`, `Source`, `Template` and
//!   `TemplateSource`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the channel stub mirror constants.

pub mod Destination;

pub mod Source;

pub mod Template;

pub mod TemplateSource;
