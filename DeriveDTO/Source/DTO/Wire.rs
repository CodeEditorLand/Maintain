//! # DeriveDTO::DTO::Wire: the DTO wire name derivation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fields`, `Name`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Wire/Fields.rs"]
pub mod Fields;

#[path = "Wire/Name.rs"]
pub mod Name;
