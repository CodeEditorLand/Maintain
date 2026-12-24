//! # Repository::Upkeep::Settings::Setting::Config: the settings table constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Calls` (the six calls one repository receives)
//!   and `Version` (the version header every call carries).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Calls;

pub mod Version;
