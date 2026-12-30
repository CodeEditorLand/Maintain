//! # Repository::Upkeep::Mirror::Rebase::Rewrite: Rewrite leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Empty`, `Move`, `Replay`, `Walk`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Empty;

pub mod Move;

pub mod Replay;

pub mod Walk;
