//! # Policy::Fallback::Incompatible
//!
//! ## What this is
//!
//! The default Land uses for whether a pass may cross an incompatible bound.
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

/// Whether a pass may move across an incompatible version bound.
pub const Const:bool = true;
