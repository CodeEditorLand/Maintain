//! # DeriveHandler::Handler::Extract::Contract: the ARRT handler extraction contract
//!
//! ## Contract
//!
//! - `Schema index`: declares `Exports`, `Skip`, `Tree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Exports.rs"]
pub mod Exports;

#[path = "Contract/Skip.rs"]
pub mod Skip;

#[path = "Contract/Tree.rs"]
pub mod Tree;
