//! # Repository::Upkeep: committing, mirroring and maintaining a repository
//!
//! ## Contract
//!
//! - `Schema index`: declares `Commit` (reset and save), `Health` (cache and
//!   remote maintenance, hooks), `Mirror` (advance, branch, merge, rebase) and
//!   `Settings` (defaults, licence, name and settings).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Commit;

pub mod Health;

pub mod Mirror;

pub mod Settings;
