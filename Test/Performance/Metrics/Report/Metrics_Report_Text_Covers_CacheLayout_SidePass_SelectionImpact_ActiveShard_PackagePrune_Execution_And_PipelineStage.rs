//! # Test::Performance::Metrics::Report::Metrics_Report_Text_Covers_CacheLayout_SidePass_SelectionImpact_ActiveShard_PackagePrune_Execution_And_PipelineStage: report text covers cache layout, side pass, selection impact, active shard, package prune, execution and pipeline stage rows.

/// Report text covers cache layout, side pass, selection impact, active shard, package prune, execution and pipeline stage rows.
#[test]
fn Metrics_Report_Text_Covers_CacheLayout_SidePass_SelectionImpact_ActiveShard_PackagePrune_Execution_And_PipelineStage()
 {
	use LibraryMaintain::Performance::{Command, Metrics};

	let mut Report =
		Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	Report.Fanout = Metrics::Report::Fanout::Struct {
		Stages: 1,
		Owners: 1,
		Runs: 1,
		Failed: 0,
	};

	Report.Cache_Layout = vec![Metrics::Cache::Layout::Struct {
		Kind: String::from("stage-cache"),

		Present: true,

		Entries: 2,

		Objects: 1,

		Total_Bytes: 180,

		Collects: 3,

		..Default::default()
	}];

	Report.Side_Pass = Some(Metrics::Side_Pass::Row {
		Hits: 1,

		Misses: 2,

		Derived: 3,

		Published: 4,

		Pruned: 5,
	});

	Report.Package_Prune =
		Some(LibraryMaintain::Build::Package::Cache::Prune_Report {
			Scanned: 4,

			Kept: 2,

			Pruned: 1,

			Corrupt: 1,

			Failed: 0,

			Objects_Removed: 1,

			Reclaimed_Bytes: 64,

			Invalidated: 1,
		});

	Report.Execution = Some(Metrics::Execution::Row::Struct {
		Tracked: 2,

		Direct: 3,

		Interactive: Metrics::Execution::Lane::Struct {
			Capacity: 2,

			Active: 1,

			..Default::default()
		},

		..Default::default()
	});

	Report.Selection = Some(Metrics::Selection::Row::Struct {
		Selection: Metrics::Selection::Counts::Struct {
			Mode: String::from("selected"),

			Selected_Total: 4,

			Impact: Some(Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(2),

				Total: Common::Notice::ContainerCount::New(3),

				..Default::default()
			}),

			..Default::default()
		},

		Outcome_Runs: 1,

		Outcome_Hits: 1,

		Outcome_Executed: 0,
	});

	Report.Verification = Some(Metrics::Verification::Row::Struct {
		Shard_Provenance: vec![
			Metrics::Verification::Shard_Provenance::Struct {
				Shard: String::from("Contract"),

				Root: String::from("root-abc"),

				Runs: 2,

				Hits: 1,

				Misses: 1,

				Uncached: 0,

				Recomputed: 1,

				Failed: 0,

				Wall_Millis: 10,
			},
		],

		Shard_Provenance_Runs: 2,

		Shard_Provenance_Hits: 1,

		Shard_Provenance_Misses: 1,

		Shard_Provenance_Recomputed: 1,

		Shard_Provenance_Failed: 0,

		Shard_Provenance_Wall_Millis: 10,

		..Default::default()
	});

	Report.Pipeline = Some(Metrics::Pipeline::Row::Struct {
		Selection: Some(String::from("regenerate")),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Some(Metrics::Selection::Impact::Struct {
			Mode: String::from("full"),

			Owners: Common::Notice::ContainerCount::New(1),

			Stages: Common::Notice::ContainerCount::New(1),

			Total: Common::Notice::ContainerCount::New(2),

			..Default::default()
		}),

		Shard_Provenance: None,

		Certificate_Outcomes: None,

		Summary: String::from("stages=1 ran=1 resumed=0 failed=0"),

		Savings: Default::default(),

		Stages: vec![Metrics::Pipeline::Stage_Row::Struct {
			Stage: String::from("gate"),

			Label: String::from("Gate"),

			Status: String::from("ran"),

			Cache: Some(String::from("uncached")),

			Why: Some(String::from("cache-disabled")),

			Changed: true,

			Detail: String::from("ok"),
		}],
	});

	let Text = Command::Report_Text(&Report);

	assert_eq!(Text, Command::Report_Text(&Report));

	let Lines: Vec<&str> = Text.lines().collect();

	let Expected_Prefixes = vec![
		"performance metrics: stages=1 owners=1 runs=1 failed=0",
		"schema: land.performance.metrics/1",
		"  cache-layout: kind=stage-cache ",
		"  side-pass-cache: hits=1 misses=2 derived=3 published=4 pruned=5",
		"  selection: mode=selected selected=4 outcome_runs=1 outcome_hits=1 outcome_executed=0",
		"  selection-impact: mode=selected ",
		"  selection-detail: changed_files=0 rows=0 ",
		"  verification: test_runs=0 ",
		"  shard-provenance: roots=0 root_all= rows=1 runs=2 hits=1 misses=1 recomputed=1 failed=0 wall=10ms",
		"    shard Contract root=root-abc runs=2 hits=1 misses=1 uncached=0 recomputed=1 failed=0 wall=10ms",
		"  verification-detail: test_skips=0 ",
		"  package-prune: scanned=4 kept=2 pruned=1 corrupt=1 failed=0 objects_removed=1 reclaimed_bytes=64 invalidated=1",
		"  execution: tracked=2 direct=3 ",
		"  pipeline: selection=regenerate passed=true bypass=false summary=stages=1 ran=1 resumed=0 failed=0",
		"  pipeline-savings: stages=0 ",
		"    pipeline-stage gate label=Gate status=ran cache=uncached why=cache-disabled changed=true detail=ok",
		"  pipeline-impact: mode=full ",
	];

	assert_eq!(Lines.len(), Expected_Prefixes.len());

	for (Line, Prefix) in Lines.iter().zip(Expected_Prefixes.iter()) {
		assert!(
			Line.starts_with(*Prefix),
			"expected prefix {Prefix:?} in {Line:?}"
		);
	}

	let Jsonl = Metrics::Render::JSONL::Fn(&Report);

	let Rows: Vec<serde_json::Value> = Jsonl
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("metrics jsonl line"))
		.collect();

	let Ordered_Kinds: Vec<&str> = Rows
		.iter()
		.map(|Each| Each["kind"].as_str().expect("jsonl kind"))
		.collect();

	assert_eq!(
		Ordered_Kinds,
		vec![
			"pipeline-stage",
			"side-pass",
			"package-prune",
			"selection",
			"verification",
			"pipeline",
			"execution",
			"fanout",
			"cache-layout",
			"shard-provenance",
			"pipeline-savings",
			"pipeline-impact",
		]
	);

	for Kind in [
		"cache-layout",
		"side-pass",
		"selection",
		"verification",
		"shard-provenance",
		"package-prune",
		"execution",
		"pipeline",
		"pipeline-stage",
		"pipeline-savings",
		"pipeline-impact",
		"fanout",
	] {
		assert_eq!(
			Rows.iter().filter(|Each| Each["kind"] == Kind).count(),
			1,
			"{Kind}"
		);
	}

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("branch json");

	assert_eq!(
		Metrics::Render::JSON::Fn(&Report),
		Metrics::Render::JSON::Fn(&Report)
	);

	let Round: Metrics::Report::Row::Struct =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("branch round trip");

	assert_eq!(Round, Report);

	assert_eq!(Json["Fanout"]["Stages"], 1);

	assert_eq!(Json["Fanout"]["Owners"], 1);

	assert_eq!(Json["Fanout"]["Runs"], 1);

	assert_eq!(Json["Fanout"]["Failed"], 0);

	assert_eq!(Json["Cache_Layout"][0]["Kind"], "stage-cache");

	assert_eq!(Json["Side_Pass"]["Hits"], 1);

	assert_eq!(Json["Package_Prune"]["Objects_Removed"], 1);

	assert_eq!(Json["Execution"]["Tracked"], 2);

	assert_eq!(Json["Selection"]["Selection"]["Impact"]["Producers"], 2);

	assert_eq!(Json["Verification"]["Shard_Provenance"][0]["Runs"], 2);

	assert_eq!(Json["Pipeline"]["Impact"]["Stages"], 1);

	assert_eq!(Json["Pipeline"]["Stages"][0]["Stage"], "gate");

	let Cache_Layout = Rows
		.iter()
		.find(|Each| Each["kind"] == "cache-layout")
		.expect("cache-layout line");

	assert_eq!(Cache_Layout["Kind"], "stage-cache");

	let Side_Pass = Rows
		.iter()
		.find(|Each| Each["kind"] == "side-pass")
		.expect("side-pass line");

	assert_eq!(Side_Pass["Hits"], 1);

	let Package_Prune = Rows
		.iter()
		.find(|Each| Each["kind"] == "package-prune")
		.expect("package-prune line");

	assert_eq!(Package_Prune["Objects_Removed"], 1);

	let Execution = Rows
		.iter()
		.find(|Each| Each["kind"] == "execution")
		.expect("execution line");

	assert_eq!(Execution["Tracked"], 2);

	let Selection = Rows
		.iter()
		.find(|Each| Each["kind"] == "selection")
		.expect("selection line");

	assert_eq!(Selection["Selection"]["Impact"]["Producers"], 2);

	let Pipeline_Stage = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-stage")
		.expect("pipeline-stage line");

	assert_eq!(Pipeline_Stage["Stage"], "gate");

	assert_eq!(Pipeline_Stage["Status"], "ran");

	let Pipeline_Impact = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-impact")
		.expect("pipeline-impact line");

	assert_eq!(Pipeline_Impact["Mode"], "full");

	assert_eq!(Pipeline_Impact["Stages"], 1);

	let Pipeline_Savings = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-savings")
		.expect("pipeline-savings line");

	assert_eq!(Pipeline_Savings["stages"], 0);

	let Shard_Provenance = Rows
		.iter()
		.find(|Each| Each["kind"] == "shard-provenance")
		.expect("shard-provenance line");

	assert_eq!(Shard_Provenance["Shard"], "Contract");

	assert_eq!(Shard_Provenance["Runs"], 2);

	let Fanout =
		Rows.iter().find(|Each| Each["kind"] == "fanout").expect("fanout line");

	assert_eq!(Fanout["Stages"], 1);

	assert_eq!(Fanout["Owners"], 1);

	assert_eq!(Fanout["Runs"], 1);

	assert_eq!(Fanout["Failed"], 0);
}
