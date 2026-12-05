//! # Policy::Fallback::Mode
//!
//! ## What this is
//!
//! The default Land uses for the pass that runs by default.
//!
//! ## Why it exists
//!
//! `Policy.json` is allowed to be partial, so every key it omits must still
//! resolve to the value Land has always behaved with. One file per default
//! keeps the value and the reason beside each other.
//!
//! ## What it refuses
//!
//! - A second default site: a verb that writes the value itself has moved a
//!   default out of this family.
//! - A dependency version: a version is a decision, never a default.

use crate::Policy::Mode::Enum;

/// The pass that runs when the file names no mode.
pub const Const:Enum = Enum::Defined;
