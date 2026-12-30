//! # DeriveEditor::Editor::Extract::Contract: the extraction contract records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Found`, `Request`, `Site`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Found.rs"]
pub mod Found;

#[path = "Contract/Request.rs"]
pub mod Request;

#[path = "Contract/Site.rs"]
pub mod Site;
