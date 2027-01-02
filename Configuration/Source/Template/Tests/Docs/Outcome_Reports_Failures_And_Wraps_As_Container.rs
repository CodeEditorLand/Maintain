//! # Template::Tests::Docs::Outcome_Reports_Failures_And_Wraps_As_Container: Assert the docs outcome reports failures and wraps as its canonical Container row.

/// Assert the docs verification outcome passes exactly when it carries no
/// failure and wraps as its canonical `ConfigurationOutcome` Container row.
#[test]
fn Outcome_Reports_Failures_And_Wraps_As_Container() {
	let Passed = crate::Template::Docs::Verify::Outcome::default();

	assert!(Passed.Passed(), "an outcome without failures passes");

	let Failed = crate::Template::Docs::Verify::Outcome {
		Element_Readmes: 2,

		Failures: vec![String::from(
			"Element/Air/README.md: missing reference link Air",
		)],

		..Default::default()
	};

	assert!(!Failed.Passed(), "an outcome with a failure fails");

	let Row = Failed.As_Container();

	assert_eq!(Row.NoticeID.as_str(), "ConfigurationOutcome:2");

	assert_eq!(Row.Body, Failed);
}
