//! # Test::Validate::Impact::impact_closure_counts_project_into_performance_selection_and_budgets: Impact closure counts project into performance selection and budgets.

/// Impact closure counts project into performance selection and budgets.
#[test]
fn impact_closure_counts_project_into_performance_selection_and_budgets() {
	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected: Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Selection = LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::From_Plan(&Plan)
		.With_Closure(&Closure);

	let Impact = Selection.Impact.as_ref().expect("impact counts");

	assert_eq!(Impact.Mode, Closure.Mode.Label());

	assert_eq!(Impact.Full_Fallback, Closure.Full_Fallback);

	assert_eq!(Impact.Owners.Value(), Closure.Owners.len() as u64);

	assert_eq!(
		Impact.Fact_Families.Value(),
		Closure.Fact_Families.len() as u64
	);

	assert_eq!(Impact.Producers.Value(), Closure.Producers.len() as u64);

	assert_eq!(Impact.Artifacts.Value(), Closure.Artifacts.len() as u64);

	assert_eq!(Impact.Stages.Value(), Closure.Stages.len() as u64);

	assert_eq!(Impact.Shards.Value(), Closure.Shards.len() as u64);

	assert_eq!(Impact.Cross_Owner.Value(), Closure.Cross_Owner.len() as u64);

	assert_eq!(Impact.Cross_Shard.Value(), Closure.Cross_Shard.len() as u64);

	assert_eq!(Impact.Reasons.Value(), Closure.Reasons.len() as u64);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Selection: Some(Selection.clone()),
			..Default::default()
		},
	);

	let Row = Report.Selection.as_ref().expect("selection row");

	assert_eq!(
		Row.Selection.Impact.as_ref().expect("impact row").Producers.Value(),
		Closure.Producers.len() as u64
	);

	let JSON = LibraryMaintain::Performance::Metrics::Render::JSON::Fn(&Report);

	assert!(JSON.contains("\"Impact\""));

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"selection\"") && Each.contains("\"Impact\"")
	}));

	for (ID, Expected) in [
		("selection.impact-total", Impact.Total.Value()),
		("selection.impact-owners", Closure.Owners.len()),
		("selection.impact-fact-families", Closure.Fact_Families.len()),
		("selection.impact-producers", Closure.Producers.len()),
		("selection.impact-artifacts", Closure.Artifacts.len()),
		("selection.impact-stages", Closure.Stages.len()),
		("selection.impact-shards", Closure.Shards.len()),
		("selection.impact-cross-owner", Closure.Cross_Owner.len()),
		("selection.impact-cross-shard", Closure.Cross_Shard.len()),
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
				&Report, ID
			),
			Some(Expected as u64),
			"{ID}"
		);
	}

	assert!(
		LibraryMaintain::Performance::Metrics::Budget::Rows::Fn()
			.iter()
			.any(|Each| Each.ID == "selection.impact-producers")
	);

	assert!(
		LibraryMaintain::Performance::Metrics::Budget::Validate::Fn()
			.is_empty()
	);

	let Without = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Selection:Some(
				LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::From_Plan(&Plan),
			),
			..Default::default()
		},
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Without,
			"selection.impact-producers"
		),
		None
	);

	assert!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Without,
			"selection.selected-total"
		)
		.is_some()
	);

	assert!(
		!LibraryMaintain::Performance::Metrics::Render::JSON::Fn(&Without)
			.contains("\"Impact\"")
	);
}

use ::ValidateModel::Report;
use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
