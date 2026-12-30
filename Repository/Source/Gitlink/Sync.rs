//! # Repository::Gitlink::Sync: move, initialise, pin and sync submodules
//!
//! ## Contract
//!
//! - `Schema index`: declares `Absorb` (move an embedded `.git` into
//!   `.git/modules`), `Init` (clone and check out every declared submodule),
//!   `Pin` (record each moved gitlink in the index) and `Sync` (copy
//!   `.gitmodules` URLs into the repository config).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Absorb;

pub mod Init;

pub mod Pin;

pub mod Sync;
