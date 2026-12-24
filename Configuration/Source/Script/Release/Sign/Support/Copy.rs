//! # Script::Release::Sign::Support::Copy: Copy leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Copy`, `CopyEach`, `CopyTree`, `Executable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Copy;

pub mod CopyEach;

pub mod CopyTree;

pub mod Executable;
