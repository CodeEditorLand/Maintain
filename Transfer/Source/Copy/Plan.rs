//! # Transfer::Copy::Plan: Plan leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Build`, `Differing`, `Same`, `Show`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Build;

pub mod Carry;

pub mod Differing;

pub mod Same;

pub mod Show;
