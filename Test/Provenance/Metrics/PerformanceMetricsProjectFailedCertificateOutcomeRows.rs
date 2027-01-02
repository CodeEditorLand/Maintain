//! # Test::Provenance::Metrics::PerformanceMetricsProjectFailedCertificateOutcomeRows: a failed certificate outcome row projects failed counts and a JSONL line carrying Passed false.

/// A failed certificate outcome row projects failed counts and a JSONL line carrying Passed false.
#[test]
fn PerformanceMetricsProjectFailedCertificateOutcomeRows() {
	let Failed = LibraryMaintain::Validate::Incremental::Outcome_Row {
		Stage: LibraryMaintain::Validate::Certificate::Stage.to_string(),

		Name: String::from("Failed.json"),

		Namespace: String::from("maintain-validate-certificate"),

		Generator: String::from("gen"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: String::from("output"),

		Passed: false,

		Cache: Hosted::Stage::Cache_Status::Miss,

		Why: Hosted::Stage::Why_Rebuilt::Input_Changed,
	};

	let Sample = LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
		Outcomes: vec![Failed],

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Certificate_Outcomes.len(), 1);

	assert_eq!(Verification.Certificate_Outcomes[0].Name, "Failed.json");

	assert!(!Verification.Certificate_Outcomes[0].Passed);

	assert_eq!(Verification.Certificate_Outcome_Hits, 0);

	assert_eq!(Verification.Certificate_Outcome_Misses, 1);

	assert_eq!(Verification.Certificate_Outcome_Passed, 0);

	assert_eq!(Verification.Certificate_Outcome_Failed, 1);

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"certificate-outcome\"")
			&& Each.contains("Failed.json")
			&& Each.contains("\"Passed\":false")
	}));
}
