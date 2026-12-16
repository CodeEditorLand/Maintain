//! # Codegen::Product::Production: whether this run is a release
//!
//! ## What this is
//!
//! One question answered from the environment: is this run a production
//! build.
//!
//! ## Why it exists
//!
//! The shell merge sourced a `.Production` sibling after every domain
//! overlay, but only for a release. The decision is read here, once, so the
//! environment merge and the script capture cannot disagree about which
//! files a release reads.
//!
//! ## What it refuses
//!
//! - A second reading: every caller asks this function, never the environment
//!   directly.
//! - A guess: an unset variable is the non-production answer, which is what the
//!   shell's `[ -n "$NODE_ENV" ]` test decided.

use FactoryMacro::T;

/// Whether the caller asked for a production build.
pub fn Fn() -> bool {
	let Node = T!(std::env::var("NODE_ENV") |> Default);

	let Profile = T!(std::env::var("Profile") |> Default);

	Node == "production"
		|| Profile.contains("release")
		|| Profile.contains("Release")
}
