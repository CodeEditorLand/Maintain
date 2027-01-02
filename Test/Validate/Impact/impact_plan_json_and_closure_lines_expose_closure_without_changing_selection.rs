//! # Test::Validate::Impact::impact_plan_json_and_closure_lines_expose_closure_without_changing_selection: Impact plan JSON and closure lines expose closure without changing selection.

/// Impact plan JSON and closure lines expose closure without changing
/// selection.
#[test]
fn impact_plan_json_and_closure_lines_expose_closure_without_changing_selection()
 {
	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected: Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Equivalent = Select::Build_With_Changed(&Root, &Request, Vec::new())
		.expect("equivalent plan");

	assert_eq!(Plan, Equivalent);

	let JSON = LibraryMaintain::Validate::Impact::Plan_JSON(&Root, &Plan)
		.expect("plan json");

	assert_eq!(JSON["schema"], "Land.ImpactSelection/1");

	assert_eq!(JSON["impact"]["schema"], "Land.ImpactClosure/1");

	assert!(JSON["impact"]["fact_families"].is_array());

	assert!(JSON["impact"]["cross_shard"].is_array());

	assert!(JSON["impact"]["cross_owner"].is_array());

	assert!(JSON["impact"]["reasons"].is_array());

	let Selection = Plan.To_JSON();

	let mut Stripped = JSON.clone();

	if let Some(Object) = Stripped.as_object_mut() {
		Object.remove("impact");
	}

	assert_eq!(Stripped, Selection);

	let Again = LibraryMaintain::Validate::Impact::Plan_JSON(&Root, &Plan)
		.expect("plan json again");

	assert_eq!(JSON, Again);

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Lines = Closure.Lines(false);

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  fact-family")));

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  cross-shard")));

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  reason")));

	assert_eq!(Lines, Closure.Lines(false));

	let Quiet = Closure.Lines(true);

	assert_eq!(Quiet.len(), 1);

	assert!(Quiet[0].starts_with("IMPACT  mode="));
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
