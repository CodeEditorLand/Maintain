//! # Test::Provenance::Support::Ledger: scratch tree, ledger fixture and selector helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Assert_Table_Selector_Changes`, `Ledger`, `Rewrite_Ledger`, `Scratch`,
//!   `Write`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Ledger/Assert_Table_Selector_Changes.rs"]
pub mod Assert_Table_Selector_Changes;

#[path = "Ledger/Ledger.rs"]
pub mod Ledger;

#[path = "Ledger/Rewrite_Ledger.rs"]
pub mod Rewrite_Ledger;

#[path = "Ledger/Scratch.rs"]
pub mod Scratch;

#[path = "Ledger/Write.rs"]
pub mod Write;
