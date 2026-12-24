//! # Test::Documentation::Documentation::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Mode`, `Scratch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Mode.rs"]
pub mod Mode;

#[path = "Support/Scratch.rs"]
pub mod Scratch;
