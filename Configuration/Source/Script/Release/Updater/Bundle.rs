//! # Script::Release::Updater::Bundle: Bundle leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Artefacts`, `Bundle_Root`, `Platform`,
//!   `Version`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Artefacts;

pub mod Bundle_Root;

pub mod Platform;

pub mod Version;
