//! # CodegenSync::Sync::Registry::SkyChannel::Constants: the Sky channel mirror source trees, destination and template constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Destination`, `Template` and `TemplateSource`;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Sky channel mirror constants.

#[path = "Constants/Destination.rs"]
pub mod Destination;

#[path = "Constants/Template.rs"]
pub mod Template;

#[path = "Constants/TemplateSource.rs"]
pub mod TemplateSource;
