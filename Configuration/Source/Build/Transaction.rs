//! # Build::Transaction: the build transaction's mechanics
//!
//! ## Contract
//!
//! - Declares the bundle handoff and its skip cache, the configuration editors,
//!   the file guard, the frontend skip cache, the build lock, the Mountain
//!   composition and the build process.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Bundle;

pub mod Edit;

pub mod Frontend;

pub mod Guard;

pub mod Lock;

pub mod Mountain;

pub mod Process;
