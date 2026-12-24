//! # Build::Transaction: the build transaction's mechanics
//!
//! ## Contract
//!
//! - Declares the bundle handoff, the configuration editors, the file guard,
//!   the build lock, the Mountain composition and the build process.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Bundle;

pub mod Edit;

pub mod Guard;

pub mod Lock;

pub mod Mountain;

pub mod Process;
