//! # Repository::Upkeep::Commit::Save::Record: Record leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Changed`, `Commit`, `Message`, `Pinned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Changed;

pub mod Commit;

pub mod Message;

pub mod Pinned;
