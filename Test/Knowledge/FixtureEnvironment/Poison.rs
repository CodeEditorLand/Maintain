//! # Test::Knowledge::FixtureEnvironment::Poison: Poison cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Poison_Source_Byte`, `Poison_Store_Row`, `Poison_Table`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Poison_Source_Byte;

pub mod Poison_Store_Row;

pub mod Poison_Table;
