//! # Policy::Fallback::Scope::Exclude: the default directories a walk skips
//!
//! ## Contract
//!
//! - `Const`: the 15 directory names a walk skips at any depth, the default for
//!   `scope.exclude`.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//! - `Dependency` stays skipped unless `Dangerous::PolicyDangerous::Dependents` is true,
//!   which re-opens it only so a named repo can be reached (mechanism:
//!   `Policy::Scope::Discover::Fences`).
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The directory names a walk skips at any depth; `Dependency` is re-opened
/// only when `Dangerous::PolicyDangerous::Dependents` is true.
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
