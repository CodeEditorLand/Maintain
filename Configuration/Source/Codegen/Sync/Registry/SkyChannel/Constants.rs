//! # Codegen::Sync::Registry::SkyChannel::Constants: the Sky channel mirror source trees, destination and template constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Destination`, `Mountain`, `Sky`, `Template`,
//!   `TemplateSource` and `Vine`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Sky channel mirror constants.

pub mod Destination;

pub mod Mountain;

pub mod Sky;

pub mod Template;

pub mod TemplateSource;

pub mod Vine;
