//! # Test::Provenance::Support: shared provenance fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Ledger`, `Shard`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Ledger.rs"]
pub mod Ledger;

#[path = "Support/Shard.rs"]
pub mod Shard;
