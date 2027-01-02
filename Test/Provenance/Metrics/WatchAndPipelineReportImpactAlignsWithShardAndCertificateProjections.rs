//! # Test::Provenance::Metrics::WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections: Watch and pipeline reports carrying impact, shard provenance and certificate outcomes project all keys and emit each JSONL line once.

/// Watch and pipeline reports carrying impact, shard provenance and certificate outcomes project all keys and emit each JSONL line once.
#[test]
fn WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections() {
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

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Some(Closure.clone()),

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	let Pipeline_Json = Pipeline.To_JSON();

	assert_eq!(Pipeline_Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Pipeline_Json["shard_provenance"]["error"], "unreadable");

	assert!(Pipeline_Json["certificate_outcomes"]["outcomes"].is_array());

	let Pipeline_Lines: Vec<serde_json::Value> = Pipeline
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Pipeline_Lines.len(), 3);

	assert_eq!(
		Pipeline_Lines
			.iter()
			.filter(|Each| Each["kind"] == "shard-provenance")
			.count(),
		1
	);

	assert_eq!(
		Pipeline_Lines
			.iter()
			.filter(|Each| Each["kind"] == "certificate-outcomes")
			.count(),
		1
	);

	assert_eq!(Pipeline_Lines[0]["kind"], "savings");

	assert_eq!(Pipeline_Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Pipeline_Lines[0]["shard_provenance"]["error"], "unreadable");

	let Pipeline_Row =
		LibraryMaintain::Performance::Metrics::Pipeline::Row::Struct::From_Report(
			&Pipeline,
		);

	assert_eq!(Pipeline_Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Pipeline_Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	let Pipeline_Detail =
		LibraryMaintain::Performance::Command::Pipeline_Row_Detail_Text(
			&Pipeline_Row,
		);

	assert_eq!(Pipeline_Detail.len(), 3);

	assert!(Pipeline_Detail[0].starts_with("  pipeline: "));

	assert!(Pipeline_Detail[1].starts_with("  pipeline-savings: "));

	assert_eq!(
		Pipeline_Detail[2],
		"    pipeline-shard-provenance-error unreadable"
	);

	let Pipeline_Text =
		LibraryMaintain::Performance::Command::Pipeline_Row_Text(&Pipeline_Row);

	assert_eq!(Pipeline_Text.len(), 3);

	assert!(Pipeline_Text[0].contains("pipeline-impact:"));

	assert!(Pipeline_Text[1].contains("pipeline-shard-provenance:"));

	assert!(Pipeline_Text[1].contains("roots=0"));

	assert!(Pipeline_Text[1].contains("certificate_cache=false"));

	assert!(Pipeline_Text[2].contains("pipeline-certificate-outcomes:"));

	assert!(Pipeline_Text[2].contains("rows=0"));

	assert!(Pipeline_Text[2].contains("collector=false"));

	assert!(
		!Pipeline_Text
			.iter()
			.any(|Each| Each.contains("pipeline-verification-prune"))
	);

	let Metrics_Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Pipeline: Some(Pipeline_Row.clone()),

			..Default::default()
		},
	);

	let Metrics_JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(
			&Metrics_Report,
		);

	assert!(
		Metrics_JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"pipeline-savings\""))
	);

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")
			&& Each.contains("\"Shard_Provenance\"")
			&& Each.contains("\"Certificate_Outcomes\"")
			&& Each.contains("\"error\":\"unreadable\"")
	}));

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"pipeline-impact\""))
			.count(),
		1
	);

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| {
				Each.contains("\"kind\":\"pipeline-shard-provenance\"")
			})
			.count(),
		1
	);

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| {
				Each.contains("\"kind\":\"pipeline-certificate-outcomes\"")
			})
			.count(),
		1
	);

	assert!(!Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-verification-prune\"")
	}));

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-provenance\"")
			&& Each.contains("\"error\":\"unreadable\"")
	}));

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-certificate-outcomes\"")
			&& Each.contains("\"outcomes\":[]")
	}));

	let Report = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: false,

		Stages: 0,

		Pipeline: Some(Pipeline),

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Watch_Json = Report.To_JSON();

	assert_eq!(Watch_Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Watch_Json["shard_provenance"]["error"], "unreadable");

	assert!(Watch_Json["certificate_outcomes"]["outcomes"].is_array());

	assert_eq!(
		Watch_Json["pipeline"]["shard_provenance"]["error"],
		"unreadable"
	);

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 4);

	let Kinds: Vec<&str> =
		Lines.iter().map(|Each| Each["kind"].as_str().unwrap_or("")).collect();

	assert_eq!(
		Kinds,
		vec!["watch", "shard-provenance", "certificate-outcomes", "impact"]
	);

	assert_eq!(Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Lines[0]["shard_provenance"]["error"], "unreadable");
}
