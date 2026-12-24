//! # Script::Release::Sign::Host: Host leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Desktop`, `Linux`, `MacOS`, `Windows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Desktop;

pub mod Linux;

pub mod MacOS;

pub mod Windows;
