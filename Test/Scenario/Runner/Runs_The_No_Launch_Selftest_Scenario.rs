//! # Test::Scenario::Runner::Runs_The_No_Launch_Selftest_Scenario: Runner Entry Run with runner-selftest passes three steps, skips one and finalizes a PASS report with the external report schema.

/// Runner Entry Run with runner-selftest passes three steps, skips one and finalizes a PASS report with the external report schema.
#[test]
fn Runs_The_No_Launch_Selftest_Scenario() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-scenario-runner", "selftest");

	let Overrides: BBTreeMap<String, String> = BBTreeMap::new();

	let Result = ::Scenario::Runner::Entry::Run::Fn(
		&Root,
		"runner-selftest",
		false,
		&Overrides,
	)
	.expect("runner-selftest runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(Result.Report.Summary.Total, 4);

	assert_eq!(Result.Report.Summary.Passed, 3);

	assert_eq!(Result.Report.Summary.Skipped, 1);

	assert_eq!(Result.Report.Summary.Failed, 0);

	assert_eq!(Result.Report.Schema, "land.scenario-runner.report/1");

	let Markdown = ::Scenario::Report::Markdown(&Result.Report);

	assert!(Markdown.contains("# Scenario report"));

	assert!(Markdown.contains("| skipped | SKIP |"));
}

use bbtree::unsync::BBTreeMap;
