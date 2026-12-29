//! # Codegen::Sync::Registry::Route::Constants: the channel route mirror source, destination and template constants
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
//! Schema index: `Constants` declares the channel route mirror constants.

pub mod Destination;

pub mod Source;

pub mod Template;

pub mod TemplateSource;
