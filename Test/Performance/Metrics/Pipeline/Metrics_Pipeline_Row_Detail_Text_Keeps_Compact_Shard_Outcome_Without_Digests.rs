//! # Test::Performance::Metrics::Pipeline::Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests: pipeline row detail text keeps the compact shard outcome without digests.

/// Pipeline row detail text keeps the compact shard outcome without digests.
#[test]
fn Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests()
 {
	use LibraryMaintain::Performance::{Command, Metrics};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	Closure.Stages.push(String::from("gate"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(serde_json::json!({
			"certificate_cache":null,
			"certificate_outcomes":[],
			"root_all":"root-all",
			"shard_outcomes":[{
				"cache":"hit",
				"name":"Contract",
				"namespace":"maintain-provenance-shard",
				"passed":true,
				"stage":"Maintain.Provenance.Shard",
				"why":"current",
			}],
			"shards":[{"root":"root-contract","shard":"Contract"}],
		})),

		Certificate_Outcomes: Some(serde_json::json!({
			"collector":null,
			"outcomes":[],
		})),
	};

	let Row = Metrics::Pipeline::Row::Struct::From_Report(&Pipeline);

	let Detail = Command::Pipeline_Row_Detail_Text(&Row);

	assert!(Detail.iter().any(|Each| {
		Each == "    pipeline-shard-outcome stage=Maintain.Provenance.Shard name=Contract namespace=maintain-provenance-shard cache=hit why=current passed=true"
	}));

	assert!(
		!Detail
			.iter()
			.any(|Each| Each.contains("pipeline-shard-outcome-detail"))
	);

	assert_eq!(
		Detail
			.iter()
			.filter(|Each| Each.contains("pipeline-certificate-outcome "))
			.count(),
		0
	);

	let Context = Command::Pipeline_Row_Text(&Row);

	assert_eq!(Context.len(), 3);

	assert!(Context[0].starts_with("  pipeline-impact: "));

	assert!(Context[1].starts_with("  pipeline-shard-provenance: "));

	assert!(Context[2].starts_with("  pipeline-certificate-outcomes: "));

	let Jsonl = Metrics::Render::JSONL::Fn(&Metrics::Build::Fn(
		&Metrics::Sample::Input::Struct {
			Pipeline: Some(Row),

			..Default::default()
		},
	));

	assert!(Jsonl.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-outcome\"")
			&& !Each.contains("input_digest")
	}));

	assert!(!Jsonl.contains("\"kind\":\"pipeline-shard-outcome-detail\""));
}
