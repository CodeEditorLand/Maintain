//! # Repository::Upkeep::Settings: the settings every fork carries
//!
//! ## Contract
//!
//! - `Schema index`: declares `Default` (the default branch every fork
//!   declares), `License` (one spelling for a repository's licence file),
//!   `Rename` (one spelling for the name of a fork) and `Setting` (the GitHub
//!   settings every fork carries).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Default;

pub mod License;

pub mod Rename;

pub mod Setting;
