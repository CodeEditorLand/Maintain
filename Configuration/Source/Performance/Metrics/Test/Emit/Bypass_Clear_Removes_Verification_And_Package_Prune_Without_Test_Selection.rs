//! # Performance::Metrics::Test::Emit::Bypass_Clear_Removes_Verification_And_Package_Prune_Without_Test_Selection: Bypass clear removes verification and package prune snapshots without a test selection.

/// Bypass clear removes verification and package prune snapshots without a test selection.
#[test]
fn Bypass_Clear_Removes_Verification_And_Package_Prune_Without_Test_Selection()
 {
	let mut Sample = Sample {
		Verification_Prune: Some(
			crate::Validate::Incremental::Prune_Report {
				Scanned: 2,

				Kept: 1,

				Pruned: 1,

				..Default::default()
			},
		),

		Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
			Scanned: 3,

			Kept: 1,

			Pruned: 2,

			..Default::default()
		}),

		..Default::default()
	};

	assert!(Sample.Test.is_none());

	crate::Performance::Metrics::Emit::Support::Clear_Bypass_Prune(&mut Sample);

	assert!(Sample.Verification_Prune.is_none());

	assert!(Sample.Package_Prune.is_none());
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
