//! # Release::Bump::Edit: Edit leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Commit`, `Named`, `Rooted`, `Stamped`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Commit;

pub mod Named;

pub mod Rooted;

pub mod Stamped;
