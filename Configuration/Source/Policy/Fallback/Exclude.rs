//! # Policy::Fallback::Exclude
//!
//! ## What this is
//!
//! The default Land uses for the directory names a walk never enters.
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

/// The directory names a walk never enters.
pub const Const:[&str; 15] = [
	"Dependency",
	"Documentation",
	"node_modules",
	"Target",
	"target",
	"dist",
	"build",
	"Archive",
	"Generated",
	".turbo",
	".astro",
	".next",
	".swc",
	".parcel-cache",
	".git",
];
