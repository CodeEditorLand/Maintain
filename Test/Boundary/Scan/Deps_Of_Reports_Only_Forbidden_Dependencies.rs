//! # Test::Boundary::Scan::Deps_Of_Reports_Only_Forbidden_Dependencies: Cargo dependency scan reports only forbidden crates.

/// Cargo dependency scan reports only forbidden crates.
#[test]
fn Fn() {

	assert_eq!(
		Boundary::Manifest::Deps_Of::Fn(
			"[package]\nname = \"Air\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nKeys = { workspace = true }\n\n[dev-dependencies]\nDriver = { workspace = true }\n"
		),

		vec![
			"[dependencies]:Water".to_string(),

			"[build-dependencies]:Keys".to_string(),

			"[dev-dependencies]:Driver".to_string(),
		]
	);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
