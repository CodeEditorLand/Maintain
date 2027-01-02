//! # Performance::Metrics::Test::Build::Build_Projects_Package_Prune_Invalidated_And_Budgets: Build projects package prune and invalidation snapshots and budgets.

/// Build projects package prune and invalidation snapshots and budgets.
#[test]
fn Build_Projects_Package_Prune_Invalidated_And_Budgets() {
	let Prune = crate::Build::Package::Cache::Prune_Report {
		Scanned: 5,

		Kept: 2,

		Pruned: 2,

		Corrupt: 1,

		Failed: 0,

		Objects_Removed: 3,

		Reclaimed_Bytes: 4096,

		Invalidated: 2,
		..Default::default()
	};

	let Report = Build(&Sample {
		Stages: vec![Record(
			"Maintain.Package.CachePrune",
			"Element/Maintain/Configuration/Source/Build/Package/Cache.rs",
			Hosted::Stage::Cache_Status::Uncached,
			Hosted::Stage::Why_Rebuilt::Always_Run,
			2,
		)],
		Package_Prune: Some(Prune.clone()),
		..Default::default()
	});

	assert_eq!(Report.Package_Prune, Some(Prune));

	// The CachePrune maintenance row stays a separate Stage row and never
	// creates a Package copy/stage row or a package copy miss.
	assert!(Report.Package.is_none());

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "reuse.package-misses"),
		Some(0)
	);

	let JSON = Render_JSON(&Report);

	assert!(JSON.contains("\"Package_Prune\""));

	let JSONL = Render_JSONL(&Report);

	assert!(
		JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"package-prune\""))
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "package.prune-pruned"),
		Some(2)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "package.prune-corrupt"),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "package.prune-failed"),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "package.prune-reclaimed-bytes"),
		Some(4096)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Report, "package.prune-invalidated"),
		Some(2)
	);

	let Empty = Build(&Sample::default());

	assert!(Empty.Package_Prune.is_none());

	assert_eq!(crate::Performance::Metrics::Budget::Value::Fn(&Empty, "package.prune-pruned"), None);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(&Empty, "package.prune-invalidated"),
		None
	);

	let JSON = Prune.To_JSON();

	assert_eq!(JSON["invalidated"], 2);

	assert_eq!(JSON["schema"], "Land.PackageCachePrune/1");
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
