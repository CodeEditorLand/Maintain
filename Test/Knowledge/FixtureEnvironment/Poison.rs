//! # Test::Knowledge::FixtureEnvironment::Poison: Poison cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Poison_Source_Byte`, `Poison_Store_Row`,
//!   `Poison_Table`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Poison/Poison_Source_Byte.rs"]
pub mod Poison_Source_Byte;

#[path = "Poison/Poison_Store_Row.rs"]
pub mod Poison_Store_Row;

#[path = "Poison/Poison_Table.rs"]
pub mod Poison_Table;
