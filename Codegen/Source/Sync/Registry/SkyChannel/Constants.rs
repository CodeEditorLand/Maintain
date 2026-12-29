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

#[path = "Constants/Destination.rs"]
pub mod Destination;

#[path = "Constants/Mountain.rs"]
pub mod Mountain;

#[path = "Constants/Sky.rs"]
pub mod Sky;

#[path = "Constants/Template.rs"]
pub mod Template;

#[path = "Constants/TemplateSource.rs"]
pub mod TemplateSource;

#[path = "Constants/Vine.rs"]
pub mod Vine;
