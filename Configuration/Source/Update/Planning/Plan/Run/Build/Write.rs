//! # Update::Planning::Plan::Run::Build::Write: Write leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `CargoSide`, `CargoWrites`, `Pin`, `Writes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CargoSide;

pub mod CargoWrites;

pub mod Pin;

pub mod Writes;
