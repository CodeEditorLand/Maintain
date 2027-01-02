//! # Test::Watch::Report::WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes: watch and pipeline reports project shard provenance and certificate outcomes.

/// Watch and pipeline reports project shard provenance and certificate outcomes.
#[test]
fn WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes() {
	let Shard = serde_json::json!({
		"certificate_cache": serde_json::Value::Null,

		"certificate_outcomes": [],

		"error": "unreadable",

		"root_all": "",

		"shard_outcomes": [],

		"shards": [],
	});

	let Certificate = serde_json::json!({
		"collector": serde_json::Value::Null,

		"outcomes": [],
	});

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	let Pipeline_Json = Pipeline.To_JSON();

	assert_eq!(Pipeline_Json["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Pipeline_Json["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),
		Some(0)
	);

	let Pipeline_Lines: Vec<serde_json::Value> = Pipeline
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Pipeline_Lines.len(), 3);

	assert_eq!(Pipeline_Lines[0]["kind"], "savings");

	assert_eq!(Pipeline_Lines[0]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Pipeline_Lines[0]["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),
		Some(0)
	);

	assert_eq!(Pipeline_Lines[1]["kind"], "shard-provenance");

	assert_eq!(Pipeline_Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(Pipeline_Lines[2]["kind"], "certificate-outcomes");

	assert_eq!(
		Pipeline_Lines[2]["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),
		Some(0)
	);

	let Report = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: false,

		Stages: 0,

		Pipeline: Some(Pipeline),

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Json = Report.To_JSON();

	assert_eq!(Json["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Json["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	assert_eq!(Json["pipeline"]["shard_provenance"]["error"], "unreadable");

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 3);

	assert_eq!(Lines[0]["kind"], "watch");

	assert_eq!(Lines[0]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Lines[0]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	assert_eq!(Lines[1]["kind"], "shard-provenance");

	assert_eq!(Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(Lines[2]["kind"], "certificate-outcomes");

	assert_eq!(
		Lines[2]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	let Dry = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: true,

		Stages: 0,

		Pipeline: None,

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	assert!(Dry.To_JSON()["shard_provenance"].is_null());

	assert!(Dry.To_JSON()["certificate_outcomes"].is_null());

	assert_eq!(Dry.To_JSONL().lines().count(), 1);

	Report.Print(true);

	Report.Print(false);

	Dry.Print(false);
}
