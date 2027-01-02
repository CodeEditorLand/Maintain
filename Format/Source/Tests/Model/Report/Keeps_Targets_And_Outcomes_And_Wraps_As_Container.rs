//! # Format::Tests::Model::Report::Keeps_Targets_And_Outcomes_And_Wraps_As_Container: Assert the run report keeps both lists and wraps as its Container row.

/// Assert the report row keeps targets and outcomes separate and wraps as the
/// canonical `FormatModelReportRow` Container row.
#[test]
fn Keeps_Targets_And_Outcomes_And_Wraps_As_Container() {
	let Target = crate::Target::Struct {
		Path: PathBuf::from("Source/Main.rs"),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Outcome = crate::Outcome::FormatOutcomeRow::Changed(&Target);

	let Report = crate::Model::Report::ModelReportRow {
		Targets: vec![Target.clone()],

		Outcomes: vec![Outcome],
	};

	assert_eq!(Report.Targets.len(), 1, "the report keeps the walked targets");

	assert_eq!(
		Report.Outcomes.len(),
		1,
		"the report keeps the native outcomes apart"
	);

	let Row = Report.As_Container();

	assert_eq!(Row.NoticeID.as_str(), "FormatModelReportRow");

	assert_eq!(Row.Body.Targets.len(), 1);

	assert_eq!(Row.Body.Outcomes.len(), 1);

	assert!(Row.Body.Outcomes[0].Changed);

	assert_eq!(Row.Body.Targets[0].Path, Target.Path);

	assert_eq!(Row.Body.Targets[0].Kind, Target.Kind);
}

use std::path::PathBuf;
