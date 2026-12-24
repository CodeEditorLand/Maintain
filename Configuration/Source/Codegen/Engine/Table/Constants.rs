//! # Codegen::Engine::Table::Constants: the Table template and tracker constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Template` and `TemplateSource`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Table template constants.

pub mod Template;

pub mod TemplateSource;
