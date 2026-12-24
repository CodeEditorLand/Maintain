//! # Script::Release::Notarize::Setup: Setup leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Find`, `NonEmpty`, `Resolve`, `Setting`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Find;

pub mod NonEmpty;

pub mod Resolve;

pub mod Setting;
