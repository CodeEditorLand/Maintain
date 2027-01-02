//! # Test::Validate::Impact::impact_closure_flows_into_validate_savings_json_and_summary: Impact closure flows into validate savings JSON and summary.

/// Impact closure flows into validate savings JSON and summary.
#[test]
fn impact_closure_flows_into_validate_savings_json_and_summary() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Savings = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert!(Savings.get("cache").is_some());

	assert!(Savings.get("run").is_some());

	assert!(Savings.get("selection").is_some());

	let Impact = &Savings["impact"];

	assert_eq!(Impact["Owners"], serde_json::json!(Closure.Owners.len()));

	assert_eq!(
		Impact["Fact_Families"],

		serde_json::json!(Closure.Fact_Families.len())
	);

	assert_eq!(Impact["Producers"], serde_json::json!(Closure.Producers.len()));

	assert_eq!(Impact["Artifacts"], serde_json::json!(Closure.Artifacts.len()));

	assert_eq!(Impact["Stages"], serde_json::json!(Closure.Stages.len()));

	assert_eq!(Impact["Shards"], serde_json::json!(Closure.Shards.len()));

	assert_eq!(
		Impact["Cross_Owner"],

		serde_json::json!(Closure.Cross_Owner.len())
	);

	assert_eq!(
		Impact["Cross_Shard"],

		serde_json::json!(Closure.Cross_Shard.len())
	);

	let Total = Closure.Owners.len()

		+ Closure.Fact_Families.len()

		+ Closure.Producers.len()

		+ Closure.Artifacts.len()

		+ Closure.Stages.len()

		+ Closure.Shards.len()

		+ Closure.Cross_Owner.len()

		+ Closure.Cross_Shard.len();

	assert_eq!(Impact["Total"], serde_json::json!(Total));

	let Again = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert_eq!(Savings, Again);

	let Text = LibraryMaintain::Validate::Incremental::Savings_Summary(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert!(Text.contains("impact_total="), "{Text}");

	assert!(Text.contains("impact_producers="), "{Text}");

	assert_eq!(
		Text,

		LibraryMaintain::Validate::Incremental::Savings_Summary(
			&Root,

			Some(&Plan),

			&[],

			"Maintain.Validate"
		)
	);

	let Full = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		None,

		&[],

		"Maintain.Validate",
	);

	assert!(Full["selection"].is_null());

	assert!(Full["impact"].is_object(), "{Full}");

	let Full_Text = LibraryMaintain::Validate::Incremental::Savings_Summary(
		&Root,

		None,

		&[],

		"Maintain.Validate",
	);

	assert!(Full_Text.starts_with("selection=full "), "{Full_Text}");

	assert!(Full_Text.contains("impact_total="), "{Full_Text}");

	let Selection = Plan.Savings_JSON();

	assert!(Selection.get("validators").is_some());
}

use LibraryMaintain::Validate::{
	Incremental,
	Select,
};

use crate::Support::Core::Root::Fn as Root;
