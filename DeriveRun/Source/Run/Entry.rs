//! # DeriveRun::Run::Entry: the derive entry and its resolution
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Imported`, `Record`, `Resolve`, `Split`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Entry/Fn.rs"]
pub mod Fn;

#[path = "Entry/Imported.rs"]
pub mod Imported;

#[path = "Entry/Record.rs"]
pub mod Record;

#[path = "Entry/Resolve.rs"]
pub mod Resolve;

#[path = "Entry/Split.rs"]
pub mod Split;
