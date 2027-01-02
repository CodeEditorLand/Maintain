//! # Test::Scenario::Runner::Runs_The_Typed_Assertion_Negative_Control: the typed assertion negative control passes every step with weird assertions inverted and records one verification outcome per typed assert and conformance-assert step.

/// The typed assertion negative control passes every step with weird assertions inverted and records one verification outcome per typed assert and conformance-assert step.
#[test]
fn Runs_The_Typed_Assertion_Negative_Control() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"land-scenario-runner",
		"negative-control",
	);

	let Overrides: BBTreeMap<String, String> = BBTreeMap::new();

	let Definition = ::Scenario::Builtin::Find("runner-negative-control")
		.expect("runner-negative-control definition");

	let Total = Definition.Steps.len();

	let Expected_Fail = Definition
		.Steps
		.iter()
		.filter(|Step| Step.Expect.as_deref() == Some("fail"))
		.count();

	let Expected_Pass = Total - Expected_Fail;

	let Result = ::Scenario::Runner::Entry::Run::Fn(
		&Root,
		"runner-negative-control",
		false,
		&Overrides,
	)
	.expect("runner-negative-control runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(Result.Report.Summary.Total, Total);

	assert_eq!(Result.Report.Summary.Passed, Total);

	assert_eq!(Result.Report.Summary.Failed, 0);

	assert_eq!(Result.Report.Summary.Errored, 0);

	let Outcomes = Result
		.Artifacts
		.get("outcomes")
		.and_then(serde_json::Value::as_array)
		.expect("outcome documents recorded");

	assert_eq!(Outcomes.len(), Total);

	assert!(Outcomes.iter().all(|Outcome| {
		Outcome["schema"] == "land.verification.outcome/1"
			&& Outcome["results"].is_array()
	}));

	let Raw_Pass =
		Outcomes.iter().filter(|Outcome| Outcome["verdict"] == "PASS").count();

	let Raw_Fail =
		Outcomes.iter().filter(|Outcome| Outcome["verdict"] == "FAIL").count();

	assert_eq!(
		Raw_Pass, Expected_Pass,
		"positive steps record raw PASS outcomes"
	);

	assert_eq!(
		Raw_Fail, Expected_Fail,
		"Expect=fail steps record raw FAIL outcomes while the step passes"
	);

	assert_eq!(Raw_Pass + Raw_Fail, Total);
}

use bbtree::unsync::BBTreeMap;
