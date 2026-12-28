//! # Test::RelayTable::Config: Config cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `KnownDangling` and `KnownUnresolved`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Config/KnownDangling.rs"]
pub mod KnownDangling;

#[path = "Config/KnownUnresolved.rs"]
pub mod KnownUnresolved;
