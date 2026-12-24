//! # Repository::Upkeep::Commit::Reset::Write: the writes a reset performs
//!
//! ## Contract
//!
//! - `Schema index`: declares `Push` (force-push the branch), `Retire`
//!   (retire the previous branch) and `Track` (point the branch at its fork
//!   upstream).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Push;

pub mod Retire;

pub mod Track;
