//! # Repository::Read::Walk: the repositories of one tree
//!
//! ## Contract
//!
//! - `Schema index`: declares `Depth` (how deep a repository sits), `Short`
//!   (the seven-character commit a report prints) and `Tree` (the repositories
//!   of one tree, root first).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Depth;

pub mod Short;

pub mod Tree;
