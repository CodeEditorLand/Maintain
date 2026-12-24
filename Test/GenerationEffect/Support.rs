//! # Test::GenerationEffect::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Echo`, `Scratch`, `Write_At`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Echo.rs"]
pub mod Echo;

#[path = "Support/Scratch.rs"]
pub mod Scratch;

#[path = "Support/Write_At.rs"]
pub mod Write_At;
