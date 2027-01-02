//! # Test::Provenance::Support::Shard: sealed shard store, table row and certificate fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Certificate_Outcomes`, `Command_Row`, `Constant_Row`, `Seed_Shard_Store`,
//!   `Service_Row`, `Shard_Certificate`, `Verified_Certificate`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Shard/Certificate_Outcomes.rs"]
pub mod Certificate_Outcomes;

#[path = "Shard/Command_Row.rs"]
pub mod Command_Row;

#[path = "Shard/Constant_Row.rs"]
pub mod Constant_Row;

#[path = "Shard/Seed_Shard_Store.rs"]
pub mod Seed_Shard_Store;

#[path = "Shard/Service_Row.rs"]
pub mod Service_Row;

#[path = "Shard/Shard_Certificate.rs"]
pub mod Shard_Certificate;

#[path = "Shard/Verified_Certificate.rs"]
pub mod Verified_Certificate;
