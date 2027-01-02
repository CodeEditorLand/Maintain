//! # Test::Validate::Selection: change-impact verification selection, sharding and CLI flags
//!
//! ## Contract
//!
//! - `Schema index`: declares `CLI`, `Impact`, `Shard`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Selection/CLI.rs"]
pub mod CLI;

#[path = "Selection/Impact.rs"]
pub mod Impact;

#[path = "Selection/Shard.rs"]
pub mod Shard;
