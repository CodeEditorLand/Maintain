//! # Gate::Check::Surface::Water_Binary: The Water binary this host built, in debug-then-release order.
//!
//! ## Contract
//!
//! - `Fn`: The Water binary this host built, in debug-then-release order.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The Water binary this host built, in debug-then-release order.
pub fn Fn(LandRoot:&std::path::Path) -> Option<std::path::PathBuf> {

	let Name = format!("Water{}", std::env::consts::EXE_SUFFIX);

	[
		LandRoot.join("Target").join("debug").join(&Name),

		LandRoot.join("Target").join("release").join(&Name),

		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("debug")
			.join(&Name),

		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("release")
			.join(&Name),
	]
	.into_iter()
	.find(|Each| Each.is_file())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
