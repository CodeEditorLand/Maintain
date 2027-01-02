//! # Test::Validate::Support::Generator: seeded deterministic generator helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Mulberry32`, `Random_Integer`,
//!   `Random_Tricky_String`, `Random_Word`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Generator/Mulberry32.rs"]
pub mod Mulberry32;

#[path = "Generator/Random_Integer.rs"]
pub mod Random_Integer;

#[path = "Generator/Random_Tricky_String.rs"]
pub mod Random_Tricky_String;

#[path = "Generator/Random_Word.rs"]
pub mod Random_Word;
