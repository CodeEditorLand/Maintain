//! # Repository::Gitlink: submodule declarations and their sync
//!
//! ## Contract
//!
//! - `Schema index`: declares `Declare` (the `.gitmodules` declaration and
//!   parsing) and `Sync` (absorbing, initialising, pinning and syncing a
//!   submodule's gitlink).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Declare;

pub mod Sync;
