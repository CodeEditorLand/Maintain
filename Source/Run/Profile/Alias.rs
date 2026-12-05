
//! # Run::Profile::Alias: the alias resolution
//!
//! ## What this is
//!
//! The one lookup that turns a name a maintainer typed into the profile it
//! names, leaving an unknown name untouched.
//!
//! ## What it refuses
//!
//! - A hardcoded alias: the table is the caller's.
//! - A rewritten name: an absent alias returns the name unchanged.

use std::collections::HashMap;

/// Resolve a profile name through the alias table.
pub fn Fn(Name:&str, Aliases:&HashMap<String, String>) -> String {
	Aliases
		.get(Name)
		.cloned()
		.unwrap_or_else(|| Name.to_string())
}
