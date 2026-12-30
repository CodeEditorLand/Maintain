//! # Repository::Upkeep::Commit::Save::Group: Group leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Depth`, `Groups`, `HeadTree`, `Label`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Depth;

pub mod Groups;

pub mod HeadTree;

pub mod Label;
