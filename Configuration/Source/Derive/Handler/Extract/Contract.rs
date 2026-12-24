//! # Derive::Handler::Extract::Contract: the ARRT handler extraction contract
//!
//! ## Contract
//!
//! - `Schema index`: declares `Exports`, `Skip`, `Tree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Exports;

pub mod Skip;

pub mod Tree;
