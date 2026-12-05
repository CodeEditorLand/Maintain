//! # Policy::Fallback::DepGroups
//!
//! ## What this is
//!
//! The default Land uses for the `package.json` blocks a pass visits.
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

/// The dependency blocks of a `package.json` a pass visits.
pub const Const:[&str; 5] = ["prod", "dev", "optional", "peer", "bundle"];
