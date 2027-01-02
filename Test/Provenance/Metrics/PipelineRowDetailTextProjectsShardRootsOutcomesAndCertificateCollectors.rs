//! # Test::Provenance::Metrics::PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors: non-empty shard provenance and certificate outcome snapshots render detail lines and matching additive JSONL row kinds.

/// Non-empty shard provenance and certificate outcome snapshots render detail lines and matching additive JSONL row kinds.
#[test]
fn PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors() {
	let Shard = serde_json::json!({
		"certificate_cache": {
			"Certificates": [{"Name": "Cert.json"}],

			"Hits": 2,

			"Misses": 1,

			"Rechecks": 0,

			"Recorded": 1
		},

		"certificate_outcomes": [{
			"cache": "hit",

			"name": "Cert.json",

			"namespace": "maintain-validate-certificate",

			"passed": true,

			"stage": "Maintain.Validate.Certificate",

			"why": "current"
		}],

		"root_all": "root-all",

		"shard_outcomes": [{
			"cache": "hit",

			"name": "Contract",

			"namespace": "maintain-provenance-shard",

			"passed": true,

			"stage": "Maintain.Provenance.Shard",

			"why": "current"
		}],

		"shards": [{"root": "root-contract", "shard": "Contract"}]
	});

	let Certificate = serde_json::json!({
		"collector": {
			"Certificates": [{"Name": "Cert.json"}],

			"Hits": 2,

			"Misses": 1,

			"Rechecks": 0,

			"Recorded": 1
		},

		"outcomes": [{
			"cache": "hit",

			"name": "Cert.json",

			"namespace": "maintain-validate-certificate",

			"passed": true,

			"stage": "Maintain.Validate.Certificate",

			"why": "current"
		}]
	});

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Row = LibraryMaintain::Performance::Metrics::Pipeline::Row::Struct::From_Report(
		&Pipeline,
	);

	let Detail =
		LibraryMaintain::Performance::Command::Pipeline_Row_Detail_Text(&Row);

	assert!(Detail.iter().any(|Each| {
		Each.as_str()
			== "    pipeline-shard-provenance-root-all root_all=root-all"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()
			== "    pipeline-shard-provenance-root shard=Contract root=root-contract"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-shard-outcome stage=Maintain.Provenance.Shard name=Contract namespace=maintain-provenance-shard cache=hit why=current passed=true"
	}));

	assert_eq!(
		Detail
			.iter()
			.filter(|Each| Each.contains("pipeline-certificate-outcome "))
			.count(),
		2
	);

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-certificate-cache hits=2 misses=1 rechecks=0 recorded=1 certificates=1"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-certificate-collector hits=2 misses=1 rechecks=0 recorded=1 certificates=1"
	}));

	let Metrics_Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Pipeline: Some(Row.clone()),

			..Default::default()
		},
	);

	let JSONL = LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(
		&Metrics_Report,
	);

	for (Kind, Count) in [
		("pipeline-shard-provenance", 1),
		("pipeline-certificate-outcomes", 1),
		("pipeline-shard-root", 1),
		("pipeline-shard-outcome", 1),
		("pipeline-certificate-outcome", 2),
		("pipeline-certificate-cache", 1),
		("pipeline-certificate-cache-row", 1),
		("pipeline-certificate-collector", 1),
		("pipeline-certificate-collector-row", 1),
	] {
		assert_eq!(
			JSONL
				.lines()
				.filter(|Each| Each.contains(&format!("\"kind\":\"{Kind}\"")))
				.count(),
			Count,
			"{Kind}"
		);
	}

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-root\"")
			&& Each.contains("\"root\":\"root-contract\"")
			&& Each.contains("\"shard\":\"Contract\"")
	}));

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-certificate-cache-row\"")
			&& Each.contains("\"Name\":\"Cert.json\"")
	}));
}
