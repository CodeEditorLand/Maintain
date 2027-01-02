//! # Performance::Metrics::Test::Emit::Release_Test_Selection_Clears_Process_Last_Prune_Context: Release test selections clear process-wide Last_Prune context.

/// Release test selections clear process-wide Last_Prune context.
#[test]
fn Release_Test_Selection_Clears_Process_Last_Prune_Context() {
	let Prune = crate::Validate::Incremental::Prune_Report {
		Scanned: 2,

		Kept: 1,

		Pruned: 1,

		..Default::default()
	};

	let mut Release = Sample {
		Verification_Prune: Some(Prune.clone()),

		Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
			Scanned: 3,
			Kept: 1,
			Pruned: 2,
			..Default::default()
		}),

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Release: true,
			Full: true,
			..Default::default()
		}),

		..Default::default()
	};

	crate::Performance::Metrics::Emit::Support::Clear_Release_Prune(&mut Release);

	assert!(Release.Verification_Prune.is_none());

	assert!(Release.Package_Prune.is_none());

	let mut Full = Sample {
		Verification_Prune: Some(Prune.clone()),

		Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
			Scanned: 3,

			Kept: 1,

			Pruned: 2,

			..Default::default()
		}),

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Full: true,
			Release: false,
			..Default::default()
		}),

		..Default::default()
	};

	crate::Performance::Metrics::Emit::Support::Clear_Release_Prune(&mut Full);

	assert!(Full.Verification_Prune.is_none());

	assert!(Full.Package_Prune.is_none());

	let mut Selected = Sample {
		Verification_Prune: Some(Prune.clone()),

		Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
			Scanned: 3,
			Kept: 1,
			Pruned: 2,
			..Default::default()
		}),

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct::default()),

		..Default::default()
	};

	crate::Performance::Metrics::Emit::Support::Clear_Release_Prune(&mut Selected);

	assert_eq!(Selected.Verification_Prune.as_ref(), Some(&Prune));

	assert!(Selected.Package_Prune.is_some());

	let mut Trace = Sample {
		Verification_Prune: Some(Prune),

		Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
			Scanned: 3,
			Kept: 1,
			Pruned: 2,
			..Default::default()
		}),

		..Default::default()
	};

	crate::Performance::Metrics::Emit::Support::Clear_Release_Prune(&mut Trace);

	assert!(Trace.Verification_Prune.is_some());

	assert!(Trace.Package_Prune.is_some());
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
