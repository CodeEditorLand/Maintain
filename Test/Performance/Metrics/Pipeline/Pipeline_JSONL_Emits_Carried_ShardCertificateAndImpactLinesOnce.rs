//! # Test::Performance::Metrics::Pipeline::Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce: pipeline JSONL emits carried shard certificate and impact lines once.

/// Pipeline JSONL emits carried shard certificate and impact lines once.
#[test]
fn Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce() {
	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned: 5,

		Kept: 3,

		Pruned: 2,

		Corrupt: 1,

		Failed: 0,

		Reclaimed_Bytes: 1024,

		Invalidated: 1,

		..Default::default()
	};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Stages.push(String::from("gate"));

	let Report = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: Some(Closure),

		Shard_Provenance: Some(
			serde_json::json!({"error": "unreadable", "shards": []}),
		),

		Certificate_Outcomes: Some(
			serde_json::json!({"collector": null, "outcomes": []}),
		),
	};

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("pipeline jsonl line"))
		.collect();

	let Kinds: Vec<&str> = Lines
		.iter()
		.map(|Each| Each["kind"].as_str().expect("jsonl kind"))
		.collect();

	assert_eq!(
		Kinds,
		vec!["savings", "shard-provenance", "certificate-outcomes"]
	);

	for Kind in ["shard-provenance", "certificate-outcomes"] {
		assert_eq!(
			Lines.iter().filter(|Each| Each["kind"] == Kind).count(),
			1,
			"{Kind}"
		);
	}

	assert_eq!(Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Lines[0]["verification_prune"]["pruned"], 2);

	assert_eq!(Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Lines[2]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	let Without = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Without_Lines: Vec<serde_json::Value> = Without
		.To_JSONL()
		.lines()
		.map(|Each| {
			serde_json::from_str(Each).expect("bypass pipeline jsonl line")
		})
		.collect();

	assert_eq!(Without_Lines.len(), 1);

	assert_eq!(Without_Lines[0]["kind"], "savings");

	assert!(Without_Lines[0]["impact"].is_null());

	assert!(Without_Lines[0]["verification_prune"].is_null());

	assert!(Without_Lines[0]["shard_provenance"].is_null());

	assert!(Without_Lines[0]["certificate_outcomes"].is_null());
}
