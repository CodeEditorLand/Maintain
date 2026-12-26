//! # Test::Boundary::Scan::Package_Deps_Of_Reports_Only_Forbidden_Packages: npm dependency scan reports only forbidden packages.

/// npm dependency scan reports only forbidden packages.
#[test]
fn Fn() {

	assert_eq!(
		Boundary::Manifest::Package_Deps_Of::Fn(
			r#"{
		"dependencies": {
			"@codeeditorland/common": "0.0.1",
			"@codeeditorland/water": "0.0.1"
		},
		"devDependencies": {
			"@codeeditorland/researchkeys": "0.0.1",
			"typescript": "7.0.2"
		},
		"peerDependencies": {
			"keys": "0.0.1"
		},
		"optionalDependencies": {
			"driver-tools": "0.0.1"
		}
	}"#
		),

		vec![
			"dependencies:@codeeditorland/water".to_string(),

			"devDependencies:@codeeditorland/researchkeys".to_string(),

			"optionalDependencies:driver-tools".to_string(),

			"peerDependencies:keys".to_string(),
		]
	);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
