//! # Test::VerifyCacheGc::Support: shared verification cache fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Has_Gate_Section`, `Identity`, `Names`, `Pass`, `Temp`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Has_Gate_Section.rs"]
pub mod Has_Gate_Section;

#[path = "Support/Identity.rs"]
pub mod Identity;

#[path = "Support/Names.rs"]
pub mod Names;

#[path = "Support/Pass.rs"]
pub mod Pass;

#[path = "Support/Temp.rs"]
pub mod Temp;
