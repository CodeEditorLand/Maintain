//! # Derive::Run::Entry: the derive entry and its resolution
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Imported`, `Record`, `Resolve`, `Split`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fn;

pub mod Imported;

pub mod Record;

pub mod Resolve;

pub mod Split;
