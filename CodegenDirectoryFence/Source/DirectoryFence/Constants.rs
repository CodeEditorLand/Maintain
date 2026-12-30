//! # CodegenDirectoryFence::DirectoryFence::Constants: producer and target constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer` and `Targets`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Producer;

pub mod Targets;
