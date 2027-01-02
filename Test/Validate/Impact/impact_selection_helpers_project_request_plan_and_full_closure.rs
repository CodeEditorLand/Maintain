//! # Test::Validate::Impact::impact_selection_helpers_project_request_plan_and_full_closure: Impact selection helpers project request plan and full closure.

/// Impact selection helpers project request plan and full closure.
#[test]
fn impact_selection_helpers_project_request_plan_and_full_closure() {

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

	let Plain =
		LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::From_Plan(&Plan);

	let For_Plan = LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::For_Plan(
		&Root,

		&Plan,
	);

	assert_eq!(For_Plan.Mode, Plain.Mode);

	assert_eq!(For_Plan.Selected_Total, Plain.Selected_Total);

	assert_eq!(
		For_Plan.Impact.as_ref().expect("impact counts").Producers,

		Closure.Producers.len()
	);

	assert_eq!(
		For_Plan,

		LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::For_Plan(&Root, &Plan)
	);

	let For_Request =
		LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::For_Request(
			&Root,

			&Request,
		)
		.expect("request selection");

	assert_eq!(For_Request, For_Plan);

	let Full =
		LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(&Root)
			.expect("full selection");

	assert_eq!(Full.Mode, "full");

	assert!(Full.Impact.is_some());

	assert_eq!(
		Full,

		LibraryMaintain::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(&Root)
			.expect("full selection again")
	);

	let Full_Closure =
		LibraryMaintain::Validate::Impact::Query_Request(
			&Root,

			&Select::Request::default(),
		)
		.expect("full query")
		.Closure();

	assert_eq!(
		Full.Impact.as_ref().expect("full impact").Total,

		LibraryMaintain::Performance::Metrics::Selection::Impact::Struct::From_Closure(
			&Full_Closure
		)
		.Total
	);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Selection:Some(Full.clone()),
			..Default::default()
		},
	);

	let Row = Report.Selection.as_ref().expect("selection row");

	assert_eq!(Row.Selection.Impact, Full.Impact);
}

use ::ValidateModel::Report;
use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
