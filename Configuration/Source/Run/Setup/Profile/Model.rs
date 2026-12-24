//! # Run::Setup::Profile::Model: one run profile and its settings
//!
//! ## Contract
//!
//! - `Schema index`: declares `Config` (the run settings of a profile),
//!   `Entry` (one run profile) and `Settings` (the run settings of a
//!   profile).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Config;

pub mod Entry;

pub mod Settings;
