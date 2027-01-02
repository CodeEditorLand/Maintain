//! # DeriveHandler::Handler::Extract::Contract: the ARRT handler extraction contract
//!
//! ## Contract
//!
//! - `Schema index`: declares `Exports` and `Tree` (helper-module exclusion is
//!   derived from the Descriptor handler targets/vocabulary resolution, not a hand list).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Exports.rs"]
pub mod Exports;

#[path = "Contract/Tree.rs"]
pub mod Tree;
