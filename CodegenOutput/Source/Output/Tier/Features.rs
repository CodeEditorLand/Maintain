//! # CodegenOutput::Output::Tier::Features: the comma-joined Cargo features the resolved environment selects
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> String`: the comma-joined
//!   Cargo features the resolved tier/flag environment selects.
//!
//! ## Limits
//!
//! - Reads only `CargoFeatures::Of`; an environment that names no gated
//!   capability or flag returns an empty string.
//! - Does not include the profile-composed features (`ReactorBackend`,
//!   `Route*`, `DevLog`); the build driver merges both sources.

/// The comma-joined Cargo features the resolved environment selects.
pub fn Fn(Environment:&bbtree::unsync::BBTreeMap<String, String>) -> String {
	super::CargoFeatures::Of(|Key| Environment.get(Key).map(String::as_str))
		.join(",")
}
