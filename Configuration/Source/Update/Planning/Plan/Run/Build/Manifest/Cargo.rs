//! # Update::Planning::Plan::Run::Build::Manifest::Cargo: Cargo leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Governed`, `Install`, `Pinned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Governed;

pub mod Install;

pub mod Pinned;
