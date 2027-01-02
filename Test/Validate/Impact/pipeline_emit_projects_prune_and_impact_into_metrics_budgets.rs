//! # Test::Validate::Impact::pipeline_emit_projects_prune_and_impact_into_metrics_budgets: Pipeline emit projects prune and impact into metrics budgets.

/// Pipeline emit projects prune and impact into metrics budgets.
#[test]
fn pipeline_emit_projects_prune_and_impact_into_metrics_budgets() {
	let _Serial = TestSupport::Serial::Fn();

	let Fixture = Scratch("pipeline-emit-budget");

	let _Cache = TestSupport::Environment::Cache::Fn(&Fixture, true);

	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned: 5,

		Kept: 3,

		Pruned: 2,

		Corrupt: 1,

		Failed: 0,

		Reclaimed_Bytes: 1024,

		Invalidated: 1,

		..Default::default()
	};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	Closure.Fact_Families.push(String::from("Service"));

	Closure.Producers.push(String::from("Maintain.Codegen"));

	Closure.Stages.push(String::from("gate"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune.clone()),

		Impact: Some(Closure.clone()),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Emitted = LibraryMaintain::Performance::Metrics::Emit::Pipeline::Fn(
		&Fixture, &Pipeline,
	)
	.expect("emit pipeline metrics");

	assert_eq!(Emitted.Verification_Prune.as_ref(), Some(&Prune));

	let Row = Emitted.Pipeline.as_ref().expect("pipeline row");

	assert_eq!(Row.Verification_Prune.as_ref(), Some(&Prune));

	assert_eq!(
		Row.Impact.as_ref().map(|Each| Each.Producers),
		Some(Closure.Producers.len())
	);

	let Stored =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(&Fixture)
			.expect("read metrics")
			.expect("stored metrics");

	assert_eq!(Stored.Verification_Prune.as_ref(), Some(&Prune));

	for (ID, Expected) in [
		("verification.prune-pruned", 2u64),
		("verification.prune-corrupt", 1),
		("verification.prune-reclaimed-bytes", 1024),
		("verification.invalidated", 1),
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
				&Stored, ID
			),
			Some(Expected),
			"{ID}"
		);
	}

	let Measured =
		LibraryMaintain::Performance::Metrics::Budget::Measure::Fn(&Stored);

	assert!(Measured.get("verification.prune-pruned").is_some());

	assert!(Measured.get("verification.invalidated").is_some());

	assert!(
		LibraryMaintain::Performance::Metrics::Budget::Check::Fn(
			&Stored, &Stored
		)
		.is_ok()
	);

	let Bypass = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Bypass_Emitted =
		LibraryMaintain::Performance::Metrics::Emit::Pipeline::Fn(
			&Fixture, &Bypass,
		)
		.expect("emit bypass pipeline metrics");

	assert!(Bypass_Emitted.Verification_Prune.is_none());

	assert!(
		Bypass_Emitted
			.Pipeline
			.as_ref()
			.expect("bypass pipeline row")
			.Verification_Prune
			.is_none()
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Bypass_Emitted,
			"verification.prune-pruned"
		),
		None
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Bypass_Emitted,
			"verification.invalidated"
		),
		None
	);

	let Bypass_Json: serde_json::Value = serde_json::from_str(
		&LibraryMaintain::Performance::Metrics::Render::JSON::Fn(
			&Bypass_Emitted,
		),
	)
	.expect("bypass metrics json");

	assert!(Bypass_Json["Verification_Prune"].is_null());

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::Report;
use LibraryMaintain::Validate::{Check, Incremental, Select};

use crate::Support::Fixture::Scratch::Fn as Scratch;
