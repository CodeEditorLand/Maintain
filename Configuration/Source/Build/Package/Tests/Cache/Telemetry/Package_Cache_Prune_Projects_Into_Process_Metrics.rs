//! # Build::Package::Tests::Cache::Telemetry::Package_Cache_Prune_Projects_Into_Process_Metrics: prune projects into the process metrics and budgets

/// Prune projects into the process metrics and budgets.
#[test]
fn Package_Cache_Prune_Projects_Into_Process_Metrics() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-metrics");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-metrics");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 0);

	assert_eq!(Report.Invalidated, 2);

	// Sample::Process::Fn reads the shared Last_Prune snapshot; Build/Budget
	// project it into the Package_Prune row and package.prune-* budget values.
	let Sample = crate::Performance::Metrics::Sample::Process::Fn(None, None);

	assert_eq!(Sample.Package_Prune.as_ref(), Some(&Report));

	let Built = crate::Performance::Metrics::Build::Fn(&Sample);

	assert_eq!(Built.Package_Prune.as_ref(), Some(&Report));

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-corrupt"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-failed"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-reclaimed-bytes"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-invalidated"
		),
		Some(2)
	);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
