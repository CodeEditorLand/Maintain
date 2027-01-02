//! # Test::Validate::Naming: acronym, full-word and legacy `.fcd` naming ratchets
//!
//! ## Contract
//!
//! - `Schema index`: declares `Acronym`, `Fcd`, `Full_Word`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Naming/Acronym.rs"]
pub mod Acronym;

#[path = "Naming/Fcd.rs"]
pub mod Fcd;

#[path = "Naming/Full_Word.rs"]
pub mod Full_Word;
