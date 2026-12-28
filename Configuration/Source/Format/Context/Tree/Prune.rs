//! # Format::Context::Tree::Prune: The directory names the walk never enters, at any depth.
//!
//! ## Contract
//!
//! - `Const`: The directory names the walk never enters, at any depth.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Tree`; the parent module owns the shared
//!   contract.

/// The directory names the walk never enters, at any depth.
pub const Const:[&str; 22] = [
	"node_modules",

	".git",

	"Target",

	"target",

	"Archive",

	"dist",

	"bin",

	"Generated",

	".generated",

	"gen",

	".turbo",

	".astro",

	".next",

	".swc",

	".parcel-cache",

	".eslintcache",

	".cache",

	".fingerprint",

	"incremental",

	"deps",

	"NODE",

	"tauri.conf.json",
];
