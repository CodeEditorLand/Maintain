//! # Run::Setup::Profile::Resolve::Alias: the alias resolution
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Aliases:&BBTreeMap<String, String>) -> String`: return the
//!   alias for `Name` when present, else `Name` unchanged.
//! - `MUST` read only the caller's `Aliases` table; no alias is built in
//!   (mechanism: the function reads only its parameter).
//! - Refuses a rewritten name when no alias matches: `unwrap_or_else` returns
//!   `Name.to_string()`.
//!
//! ## Limits
//!
//! - Does not follow chained aliases; one lookup only.
//! - Does not detect cycles or validate the alias target.

/// Resolve a profile name through the alias table.
pub fn Fn(Name:&str, Aliases:&BBTreeMap<String, String>) -> String {
	Aliases.get(Name).cloned().unwrap_or_else(|| Name.to_string())
}

use bbtree::unsync::BBTreeMap;
