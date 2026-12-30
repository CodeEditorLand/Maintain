//! # Repository::Upkeep::Commit::Save::Write: Write leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `One`, `Sparse`, `Staged`, `TreeOf`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod One;

pub mod Sparse;

pub mod Staged;

pub mod TreeOf;
