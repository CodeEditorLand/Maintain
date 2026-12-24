//! # Script::Release::Updater::Command: Command leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `NonEmpty`, `Run`, `Setting`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod NonEmpty;

pub mod Run;

pub mod Setting;
