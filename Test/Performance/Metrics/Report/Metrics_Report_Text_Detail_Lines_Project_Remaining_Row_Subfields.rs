//! # Test::Performance::Metrics::Report::Metrics_Report_Text_Detail_Lines_Project_Remaining_Row_Subfields: report text detail lines project the remaining row subfields.

/// Report text detail lines project the remaining row subfields.
#[test]
fn Metrics_Report_Text_Detail_Lines_Project_Remaining_Row_Subfields() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let mut Report =
		Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	Report.Stages = vec![Metrics::Stage::Row::Struct {
		Stage: String::from("Maintain.Gate"),

		Owner: String::from("Element/Maintain/Configuration/Source/Gate.rs"),

		Runs: 1,

		Misses: 1,

		Changed: 1,

		Wall_Millis: 10,

		Wall_Millis_Max: 10,

		CPU_Millis: 8,

		Peak_Memory_Max: 1024,

		Hit_Wall_Millis: 0,

		Rebuild_Wall_Millis: 10,

		Why: vec![::PerformanceDocumentation::Why_Row {
			Reason: String::from("cold"),
			Count: 1,
		}],

		..Default::default()
	}];

	Report.Cache = Some(Metrics::Cache::Row::Struct {
		Hits: 1,

		Writes: 9,

		Expired: 1,

		Corrupt_Removed: 2,

		Temps: 3,

		Objects: 4,

		Leased_Refused: 1,

		Locked_Refused: 1,

		Pruned: 5,

		Compaction_Evaluations: 2,

		Compactions: 1,

		Compaction_Skipped: 1,

		Compaction_Reclaimed_Bytes: 1024,

		Compaction_Last_Reclaimable_Bytes: 2048,

		Compaction_Last_Reclaimed_Bytes: 512,

		Garbage_Removed: 6,

		Garbage_Errors: 1,

		Migration_Migrated: 7,

		Migration_Kept: 8,

		Migration_Undecodable: 1,

		Migration_Rolled_Back: 1,

		Migration_Index_Repaired: 1,

		Migration_Index_Removed: 1,

		Migration_Manifest_Repaired: 1,

		Corruption_Isolated: 1,

		Shards: vec![Metrics::Cache::Shard::Struct {
			Label: String::from("contract"),

			Compaction_Evaluations: 1,

			Compactions: 1,

			Compaction_No_Progress: 1,

			Compaction_Skipped: 1,

			Compaction_Failed: 0,

			Compaction_Reclaimed_Bytes: 64,

			Compaction_Last_Reclaimable_Bytes: 128,

			Compaction_Last_Reclaimed_Bytes: 32,

			Garbage_Removed: 2,

			Garbage_Errors: 1,

			Migration_Migrated: 1,

			Migration_Kept: 1,

			Migration_Undecodable: 0,

			Migration_Rolled_Back: 0,

			Migration_Index_Repaired: 1,

			Migration_Index_Removed: 1,

			Migration_Manifest_Repaired: 1,

			Corruption_Isolated: 1,
		}],

		..Default::default()
	});

	Report.Fact_Scan = Some(Metrics::Fact::Struct {
		Files: 10,

		Scanned: 8,

		Skipped: 2,

		Symbols_Cached: 4,

		Symbols_Parsed: 3,

		Bytes_Cached: 50,

		Cache_Writes: 1,

		Cache_Errors: 1,

		Pruned: 1,

		Index_Updates: 1,

		Manifest_Writes: 1,

		Cache_Enabled: true,

		Cache_Read_Only: false,

		Threads: 4,

		Read_Ms: 5,

		Symbols_Ms: 6,

		Collect_Ms: 7,

		Merge_Ms: 8,

		..Default::default()
	});

	Report.Scan = Some(Metrics::Scan::Struct {
		File_Hits: 1,

		Parsed_Persisted_Hits: 2,

		Parsed_Persisted_Misses: 1,

		Parsed_Writes: 3,

		Directory_Persisted_Hits: 4,

		Directory_Persisted_Misses: 1,

		Directory_Writes: 5,

		Gc_Runs: 6,

		Gc_Removed: 7,

		Gc_Kept: 8,

		Gc_Errors: 1,

		..Default::default()
	});

	Report.Documentation = Some(::PerformanceDocumentation::Row {
		Template_Card_Hits: 1,

		Why: vec![::PerformanceDocumentation::Why_Row {
			Reason: String::from("cold"),
			Count: 2,
		}],

		..Default::default()
	});

	Report.Package = Some(Metrics::Package::Row {
		Copy_Misses: 1,

		Copy_Why: vec![::PerformanceDocumentation::Why_Row {
			Reason: String::from("input-changed"),

			Count: 1,
		}],

		Stage_Why: vec![::PerformanceDocumentation::Why_Row {
			Reason: String::from("cold"),

			Count: 2,
		}],

		..Default::default()
	});

	Report.Selection = Some(Metrics::Selection::Row::Struct {
		Selection: Metrics::Selection::Counts::Struct {
			Mode: String::from("selected"),

			Changed_Files: 2,

			Selected_Rows: 1,

			Selected_Generators: 2,

			Selected_Validators: 3,

			Selected_Gates: 4,

			Selected_Unit_Tests: 5,

			Selected_Vitest_Tests: 6,

			Selected_Scenarios: 7,

			Selected_Probes: 8,

			Selected_Shards: 9,

			Selected_Total: 45,

			..Default::default()
		},

		Outcome_Runs: 1,

		Outcome_Hits: 1,

		Outcome_Executed: 0,
	});

	Report.Verification = Some(Metrics::Verification::Row::Struct {
		Test_Skips: 3,

		Test_Changed: 1,

		Test_Hit_Wall_Millis: 4,

		Test_Rebuild_Wall_Millis: 5,

		Shard_Wall_Millis: 6,

		Scenario_Rebuild_Wall_Millis: 7,

		Outcomes_Hits: 1,

		Outcomes_Misses: 2,

		Outcomes_Repairs: 3,

		Outcomes_Skips: 4,

		Outcomes_Uncached: 5,

		Outcomes_Passed: 6,

		Outcomes_Failed: 7,

		Test_Why: vec![::PerformanceDocumentation::Why_Row {
			Reason: String::from("cold"),

			Count: 2,
		}],

		Outcome_Stages: vec![Metrics::Verification::Outcome_Stage::Struct {
			Stage: String::from("Maintain.Gate"),

			Total: 2,

			Hits: 1,

			Misses: 1,

			Passed: 1,
		}],

		Shard_Roots: vec![Metrics::Verification::Shard_Root::Struct {
			Shard: String::from("Contract"),

			Root: String::from("root-abc"),
		}],

		Shard_Root_All: String::from("root-all"),

		Certificate_Outcomes: vec![
			Metrics::Verification::Certificate_Outcome::Struct {
				Name: String::from("c"),

				Cache: String::from("hit"),

				Why: String::from("current"),

				Passed: true,

				Input_Digest: String::from("in"),

				Output_Digest: String::from("out"),
			},
		],

		Certificate_Outcome_Hits: 1,

		Certificate_Outcome_Misses: 0,

		Certificate_Outcome_Passed: 1,

		Certificate_Outcome_Failed: 0,

		Certificate: Some(Metrics::Certificate::Row {
			Hits: 1,

			Misses: 0,

			Rechecks: 0,

			Recorded: 1,

			Certificates: vec![Metrics::Certificate::Certificate_Row {
				Name: String::from("cert"),

				Hits: 1,

				Misses: 0,

				Rechecks: 0,

				Recorded: 1,
			}],
		}),

		Test: Some(Metrics::Selection::Test::Struct {
			Mode: String::from("selected"),

			Changed_Files: 3,

			Unmapped_Files: 1,

			Selected_Suites: 2,

			..Default::default()
		}),

		Shard_Provenance: vec![
			Metrics::Verification::Shard_Provenance::Struct {
				Shard: String::from("Contract"),

				Root: String::from("root-abc"),

				Runs: 0,

				..Default::default()
			},
		],

		..Default::default()
	});

	Report.Verification_Prune =
		Some(LibraryMaintain::Validate::Incremental::Prune_Report {
			Scanned: 4,

			Kept: 2,

			Pruned: 1,

			Corrupt: 1,

			Failed: 0,

			Reclaimed_Bytes: 64,

			Invalidated: 1,

			Namespaces: vec![
				LibraryMaintain::Validate::Incremental::Prune_Namespace_Row {
					Namespace: String::from("maintain-test"),

					Stage: String::from("Maintain.Test"),

					Scanned: 4,

					Kept: 2,

					Pruned: 1,

					Corrupt: 1,

					Failed: 0,
				},
			],

			..Default::default()
		});

	Report.Pipeline = Some(Metrics::Pipeline::Row::Struct {
		Selection:Some(String::from("regenerate")),

		Passed:true,

		Bypass:false,

		Verification_Prune:Some(LibraryMaintain::Validate::Incremental::Prune_Report {
			Scanned:2,

			Kept:1,

			Pruned:1,

			Corrupt:0,

			Failed:0,

			Reclaimed_Bytes:32,

			Invalidated:0,

			Namespaces:vec![LibraryMaintain::Validate::Incremental::Prune_Namespace_Row {
				Namespace:String::from("maintain-regenerate"),

				Stage:String::from("Maintain.Regenerate"),

				Scanned:2,

				Kept:1,

				Pruned:1,

				Corrupt:0,

				Failed:0,
			}],

			..Default::default()
		}),

		Impact:None,

		Shard_Provenance:Some(serde_json::json!({
			"certificate_cache":{
				"Certificates":[{"Hits":1,"Misses":0,"Name":"cert","Rechecks":0,"Recorded":1}],
				"Hits":1,
				"Misses":0,
				"Rechecks":0,
				"Recorded":1,
			},
			"certificate_outcomes":[{
				"cache":"hit",
				"configuration_digest":"cert-config",
				"generator":"Maintain.Validate",
				"input_digest":"cert-in",
				"name":"cert",
				"namespace":"maintain-validate-certificate",
				"output_digest":"cert-out",
				"passed":true,
				"stage":"Maintain.Validate.Certificate",
				"why":"current",
			}],
			"root_all":"all-root",
			"shard_outcomes":[{
				"cache":"hit",
				"configuration_digest":"shard-config",
				"generator":"Maintain.Provenance",
				"input_digest":"shard-in",
				"name":"Contract",
				"namespace":"maintain-provenance-shard",
				"output_digest":"shard-out",
				"passed":true,
				"stage":"Maintain.Provenance.Shard",
				"why":"current",
			}],
			"shards":[{"root":"root-abc","shard":"Contract"}],
		})),

		Certificate_Outcomes:Some(serde_json::json!({
			"collector":{
				"Certificates":[{"Hits":1,"Misses":0,"Name":"cert","Rechecks":0,"Recorded":1}],
				"Hits":1,
				"Misses":0,
				"Rechecks":0,
				"Recorded":1,
			},
			"outcomes":[{
				"cache":"hit",
				"configuration_digest":"cert-config",
				"generator":"Maintain.Validate",
				"input_digest":"cert-in",
				"name":"cert",
				"namespace":"maintain-validate-certificate",
				"output_digest":"cert-out",
				"passed":true,
				"stage":"Maintain.Validate.Certificate",
				"why":"current",
			}],
		})),

		Summary:String::from("stages=0 ran=0 resumed=0 failed=0"),

		Savings:Default::default(),

		Stages:Vec::new(),
	});

	let Stage_Lines = Command::Stage_Row_Detail_Text(&Report.Stages[0]);

	assert_eq!(Stage_Lines, Command::Stage_Row_Detail_Text(&Report.Stages[0]));

	assert_eq!(Stage_Lines.len(), 2);

	assert!(Stage_Lines[0].starts_with(
		"    stage-detail Maintain.Gate [Element/Maintain/Configuration/Source/Gate.rs] "
	));

	for Part in [
		"changed=1",
		"wall_max=10ms",
		"cpu=8ms",
		"peak_memory_max=1024",
		"hit_wall=0ms",
		"rebuild_wall=10ms",
	] {
		assert!(Stage_Lines[0].contains(Part), "{Part}: {}", Stage_Lines[0]);
	}

	assert_eq!(Stage_Lines[1], "    stage-why reason=cold count=1");

	let Cache_Lines =
		Command::Cache_Row_Detail_Text(Report.Cache.as_ref().expect("cache"));

	assert_eq!(
		Cache_Lines,
		Command::Cache_Row_Detail_Text(Report.Cache.as_ref().expect("cache"))
	);

	assert_eq!(Cache_Lines.len(), 2);

	assert!(Cache_Lines[0].starts_with("  cache-detail: "));

	for Part in [
		"writes=9",
		"expired=1",
		"corrupt_removed=2",
		"temps=3",
		"objects=4",
		"leased_refused=1",
		"locked_refused=1",
		"pruned=5",
		"compaction_evaluations=2",
		"compactions=1",
		"compaction_skipped=1",
		"compaction_reclaimed_bytes=1024",
		"compaction_last_reclaimable_bytes=2048",
		"compaction_last_reclaimed_bytes=512",
		"garbage_removed=6",
		"garbage_errors=1",
		"migration_migrated=7",
		"migration_kept=8",
		"migration_undecodable=1",
		"migration_rolled_back=1",
		"migration_index_repaired=1",
		"migration_index_removed=1",
		"migration_manifest_repaired=1",
		"corruption_isolated=1",
	] {
		assert!(Cache_Lines[0].contains(Part), "{Part}: {}", Cache_Lines[0]);
	}

	assert!(Cache_Lines[1].starts_with("    cache-shard contract "));

	for Part in [
		"compaction_no_progress=1",
		"compaction_failed=0",
		"compaction_reclaimed_bytes=64",
		"garbage_removed=2",
		"migration_migrated=1",
		"corruption_isolated=1",
	] {
		assert!(Cache_Lines[1].contains(Part), "{Part}: {}", Cache_Lines[1]);
	}

	let Selection_Line = Command::Selection_Row_Detail_Text(
		Report.Selection.as_ref().expect("selection row"),
	);

	assert!(Selection_Line.starts_with("  selection-detail: "));

	for Part in [
		"changed_files=2",
		"rows=1",
		"generators=2",
		"validators=3",
		"gates=4",
		"unit_tests=5",
		"vitest_tests=6",
		"scenarios=7",
		"probes=8",
		"shards=9",
		"selected_total=45",
	] {
		assert!(Selection_Line.contains(Part), "{Part}: {Selection_Line}");
	}

	let Verification_Lines = Command::Verification_Row_Detail_Text(
		Report.Verification.as_ref().expect("verification row"),
	);

	assert_eq!(
		Verification_Lines,
		Command::Verification_Row_Detail_Text(
			Report.Verification.as_ref().expect("verification row")
		)
	);

	assert_eq!(Verification_Lines.len(), 7);

	assert!(Verification_Lines[0].starts_with("  verification-detail: "));

	for Part in [
		"test_skips=3",
		"test_changed=1",
		"test_hit_wall=4ms",
		"test_rebuild_wall=5ms",
		"shard_wall=6ms",
		"scenario_rebuild_wall=7ms",
		"outcomes_hits=1",
		"outcomes_misses=2",
		"outcomes_repairs=3",
		"outcomes_skips=4",
		"outcomes_uncached=5",
		"outcomes_passed=6",
		"outcomes_failed=7",
	] {
		assert!(
			Verification_Lines[0].contains(Part),
			"{Part}: {}",
			Verification_Lines[0]
		);
	}

	assert_eq!(Verification_Lines[1], "    test-why reason=cold count=2");

	assert_eq!(
		Verification_Lines[2],
		"    outcome-stage Maintain.Gate total=2 hits=1 misses=1 passed=1"
	);

	assert_eq!(Verification_Lines[3], "    shard-root Contract root=root-abc");

	assert_eq!(
		Verification_Lines[4],
		"    shard-provenance-idle Contract root=root-abc runs=0 hits=0 misses=0 uncached=0 recomputed=0 failed=0 wall=0ms"
	);

	assert_eq!(
		Verification_Lines[5],
		"    certificate-outcome c cache=hit why=current passed=true input_digest=in output_digest=out"
	);

	assert_eq!(
		Verification_Lines[6],
		"    certificate-row cert hits=1 misses=0 rechecks=0 recorded=1"
	);

	let Test_Line = Command::Test_Selection_Detail_Text(
		Report
			.Verification
			.as_ref()
			.expect("verification row")
			.Test
			.as_ref()
			.expect("test selection"),
	);

	assert_eq!(Test_Line, "  test-detail: changed_files=3 unmapped_files=1");

	let Prune_Lines = Command::Verification_Prune_Detail_Text(
		Report.Verification_Prune.as_ref().expect("verification prune"),
	);

	assert_eq!(
		Prune_Lines,
		Command::Verification_Prune_Detail_Text(
			Report.Verification_Prune.as_ref().expect("verification prune")
		)
	);

	assert_eq!(
		Prune_Lines,
		vec![String::from(
			"    verification-prune-namespace maintain-test stage=Maintain.Test scanned=4 kept=2 pruned=1 corrupt=1 failed=0"
		)]
	);

	let Pipeline_Lines = Command::Pipeline_Row_Detail_Text(
		Report.Pipeline.as_ref().expect("pipeline row"),
	);

	assert_eq!(
		Pipeline_Lines,
		Command::Pipeline_Row_Detail_Text(
			Report.Pipeline.as_ref().expect("pipeline row")
		)
	);

	assert_eq!(Pipeline_Lines.len(), 13);

	assert_eq!(
		Pipeline_Lines[0],
		"  pipeline: selection=regenerate passed=true bypass=false summary=stages=0 ran=0 resumed=0 failed=0"
	);

	assert_eq!(
		Pipeline_Lines[1],
		"  pipeline-savings: stages=0 ran=0 resumed=0 failed=0 hits=0 misses=0 repairs=0 skips=0 uncached=0"
	);

	assert_eq!(
		Pipeline_Lines[2],
		"    pipeline-verification-prune-namespace maintain-regenerate stage=Maintain.Regenerate scanned=2 kept=1 pruned=1 corrupt=0 failed=0"
	);

	assert_eq!(
		Pipeline_Lines[3],
		"    pipeline-shard-provenance-root-all root_all=all-root"
	);

	assert_eq!(
		Pipeline_Lines[4],
		"    pipeline-shard-provenance-root shard=Contract root=root-abc"
	);

	assert_eq!(
		Pipeline_Lines[5],
		"    pipeline-shard-outcome stage=Maintain.Provenance.Shard name=Contract namespace=maintain-provenance-shard cache=hit why=current passed=true"
	);

	assert_eq!(
		Pipeline_Lines[6],
		"    pipeline-shard-outcome-detail stage=Maintain.Provenance.Shard name=Contract generator=Maintain.Provenance input_digest=shard-in configuration_digest=shard-config output_digest=shard-out"
	);

	assert_eq!(
		Pipeline_Lines[7],
		"    pipeline-certificate-outcome stage=Maintain.Validate.Certificate name=cert namespace=maintain-validate-certificate cache=hit why=current passed=true generator=Maintain.Validate input_digest=cert-in configuration_digest=cert-config output_digest=cert-out"
	);

	assert_eq!(
		Pipeline_Lines[8],
		"    pipeline-certificate-cache hits=1 misses=0 rechecks=0 recorded=1 certificates=1"
	);

	assert_eq!(
		Pipeline_Lines[9],
		"    pipeline-certificate-cache-row cert hits=1 misses=0 rechecks=0 recorded=1"
	);

	assert_eq!(
		Pipeline_Lines[10],
		"    pipeline-certificate-collector hits=1 misses=0 rechecks=0 recorded=1 certificates=1"
	);

	assert_eq!(
		Pipeline_Lines[11],
		"    pipeline-certificate-collector-row cert hits=1 misses=0 rechecks=0 recorded=1"
	);

	assert_eq!(
		Pipeline_Lines[12],
		"    pipeline-certificate-outcome stage=Maintain.Validate.Certificate name=cert namespace=maintain-validate-certificate cache=hit why=current passed=true generator=Maintain.Validate input_digest=cert-in configuration_digest=cert-config output_digest=cert-out"
	);

	let Fact_Line = Command::Fact_Row_Detail_Text(
		Report.Fact_Scan.as_ref().expect("fact row"),
	);

	assert!(Fact_Line.starts_with("  fact-scan-detail: "));

	for Part in [
		"scanned=8",
		"skipped=2",
		"symbols_cached=4",
		"symbols_parsed=3",
		"bytes_cached=50",
		"cache_writes=1",
		"cache_errors=1",
		"pruned=1",
		"index_updates=1",
		"manifest_writes=1",
		"cache_enabled=true",
		"cache_read_only=false",
		"threads=4",
		"read_ms=5",
		"symbols_ms=6",
		"collect_ms=7",
		"merge_ms=8",
	] {
		assert!(Fact_Line.contains(Part), "{Part}: {Fact_Line}");
	}

	let Scan_Line =
		Command::Scan_Row_Detail_Text(Report.Scan.as_ref().expect("scan row"));

	assert!(Scan_Line.starts_with("  scan-cache-detail: "));

	for Part in [
		"parsed_persisted_hits=2",
		"parsed_persisted_misses=1",
		"parsed_writes=3",
		"directory_persisted_hits=4",
		"directory_persisted_misses=1",
		"directory_writes=5",
		"gc_runs=6",
		"gc_removed=7",
		"gc_kept=8",
		"gc_errors=1",
	] {
		assert!(Scan_Line.contains(Part), "{Part}: {Scan_Line}");
	}

	let Package_Why = Command::Package_Row_Why_Text(
		Report.Package.as_ref().expect("package"),
	);

	assert_eq!(
		Package_Why,
		vec![
			String::from("    package-why copy reason=input-changed count=1"),
			String::from("    package-why stage reason=cold count=2"),
		]
	);

	let Documentation_Why = Command::Documentation_Row_Why_Text(
		Report.Documentation.as_ref().expect("documentation"),
	);

	assert_eq!(
		Documentation_Why,
		vec![String::from("    documentation-why reason=cold count=2")]
	);

	let Text = Command::Report_Text(&Report);

	assert_eq!(Text, Command::Report_Text(&Report));

	let Text_Lines: Vec<&str> = Text.lines().collect();

	let Expected_Prefixes = vec![
		"performance metrics: stages=",
		"schema: land.performance.metrics/1",
		"  Maintain.Gate [Element/Maintain/Configuration/Source/Gate.rs] runs=",
		"    stage-detail Maintain.Gate [Element/Maintain/Configuration/Source/Gate.rs] ",
		"    stage-why reason=cold count=1",
		"  cache: ",
		"  cache-detail: ",
		"    cache-shard contract ",
		"  fact-scan: ",
		"  fact-scan-detail: ",
		"  scan-cache: ",
		"  scan-cache-detail: ",
		"  documentation: ",
		"    documentation-why reason=cold count=2",
		"  selection: ",
		"  selection-detail: ",
		"  verification: ",
		"  test: ",
		"  test-detail: changed_files=3 unmapped_files=1",
		"  shard-provenance: ",
		"  certificate-cache: ",
		"  certificate-outcomes: ",
		"  verification-detail: ",
		"    test-why reason=cold count=2",
		"    outcome-stage Maintain.Gate ",
		"    shard-root Contract root=root-abc",
		"    shard-provenance-idle Contract ",
		"    certificate-outcome c ",
		"    certificate-row cert ",
		"  verification-prune: ",
		"    verification-prune-namespace maintain-test ",
		"  package: ",
		"    package-why copy reason=input-changed count=1",
		"    package-why stage reason=cold count=2",
		"  pipeline: selection=regenerate ",
		"  pipeline-savings: ",
		"    pipeline-verification-prune-namespace maintain-regenerate ",
		"    pipeline-shard-provenance-root-all root_all=all-root",
		"    pipeline-shard-provenance-root shard=Contract root=root-abc",
		"    pipeline-shard-outcome stage=Maintain.Provenance.Shard ",
		"    pipeline-shard-outcome-detail stage=Maintain.Provenance.Shard ",
		"    pipeline-certificate-outcome stage=Maintain.Validate.Certificate ",
		"    pipeline-certificate-cache ",
		"    pipeline-certificate-cache-row cert ",
		"    pipeline-certificate-collector ",
		"    pipeline-certificate-collector-row cert ",
		"    pipeline-certificate-outcome stage=Maintain.Validate.Certificate ",
		"  pipeline-verification-prune: ",
		"  pipeline-shard-provenance: ",
		"  pipeline-certificate-outcomes: ",
	];

	assert_eq!(Text_Lines.len(), Expected_Prefixes.len());

	for (Line, Prefix) in Text_Lines.iter().zip(Expected_Prefixes.iter()) {
		assert!(
			Line.starts_with(*Prefix),
			"expected prefix {Prefix:?} in {Line:?}"
		);
	}

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("metrics json");

	assert_eq!(Json["Cache"]["Writes"], 9);

	assert_eq!(Json["Stages"][0]["Changed"], 1);

	assert_eq!(Json["Cache"]["Shards"][0]["Label"], "contract");

	assert_eq!(Json["Fact_Scan"]["Scanned"], 8);

	assert_eq!(Json["Scan"]["Gc_Runs"], 6);

	assert_eq!(Json["Selection"]["Selection"]["Changed_Files"], 2);

	assert_eq!(Json["Verification"]["Test_Why"][0]["Reason"], "cold");

	assert_eq!(
		Json["Verification"]["Outcome_Stages"][0]["Stage"],
		"Maintain.Gate"
	);

	assert_eq!(Json["Verification"]["Shard_Roots"][0]["Shard"], "Contract");

	assert_eq!(Json["Verification"]["Certificate_Outcomes"][0]["Name"], "c");

	assert_eq!(
		Json["Verification"]["Certificate"]["Certificates"][0]["Name"],
		"cert"
	);

	assert_eq!(Json["Verification"]["Test"]["Changed_Files"], 3);

	assert_eq!(Json["Verification"]["Shard_Provenance"][0]["Runs"], 0);

	assert_eq!(
		Json["Verification_Prune"]["Namespaces"][0]["Namespace"],
		"maintain-test"
	);

	assert_eq!(
		Json["Pipeline"]["Verification_Prune"]["Namespaces"][0]["Namespace"],
		"maintain-regenerate"
	);

	assert_eq!(Json["Pipeline"]["Shard_Provenance"]["root_all"], "all-root");

	assert_eq!(
		Json["Pipeline"]["Certificate_Outcomes"]["outcomes"][0]["name"],
		"cert"
	);

	assert_eq!(
		Json["Pipeline"]["Shard_Provenance"]["shard_outcomes"][0]["input_digest"],
		"shard-in"
	);

	assert_eq!(
		Json["Pipeline"]["Certificate_Outcomes"]["outcomes"][0]["configuration_digest"],
		"cert-config"
	);

	assert_eq!(Json["Documentation"]["Why"][0]["Count"], 2);

	assert_eq!(Json["Package"]["Copy_Why"][0]["Reason"], "input-changed");

	assert_eq!(
		Command::Schema_Text(&Report),
		"schema: land.performance.metrics/1"
	);

	let Round: Metrics::Report::Row::Struct =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("metrics round trip");

	assert_eq!(Round, Report);

	let mut Json_Keys: Vec<&str> = Json
		.as_object()
		.expect("metrics object")
		.keys()
		.map(String::as_str)
		.collect();

	let mut Expected_Json_Keys = vec![
		"Cache",
		"Cache_Layout",
		"Documentation",
		"Execution",
		"Fact_Scan",
		"Fanout",
		"Package",
		"Package_Prune",
		"Pipeline",
		"Scan",
		"Schema",
		"Selection",
		"Side_Pass",
		"Stages",
		"Verification",
		"Verification_Prune",
	];

	Json_Keys.sort();

	Expected_Json_Keys.sort();

	assert_eq!(Json_Keys, Expected_Json_Keys);

	let Jsonl = Metrics::Render::JSONL::Fn(&Report);

	assert_eq!(Jsonl, Metrics::Render::JSONL::Fn(&Report));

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
			"stage",
			"why",
			"cache",
			"fact-scan",
			"scan",
			"documentation",
			"package",
			"selection",
			"verification",
			"verification-prune",
			"pipeline",
			"fanout",
			"test",
			"shard-provenance",
			"certificate-outcome",
			"certificate",
			"cache-shard",
			"documentation-why",
			"package-why",
			"package-why",
			"test-why",
			"outcome-stage",
			"shard-root",
			"certificate-row",
			"pipeline-savings",
			"pipeline-verification-prune",
			"pipeline-shard-provenance",
			"pipeline-certificate-outcomes",
			"verification-prune-namespace",
			"pipeline-verification-prune-namespace",
			"pipeline-shard-root",
			"pipeline-shard-outcome",
			"pipeline-certificate-outcome",
			"pipeline-certificate-cache",
			"pipeline-certificate-cache-row",
			"pipeline-certificate-collector",
			"pipeline-certificate-collector-row",
			"pipeline-certificate-outcome",
		]
	);

	for Line in Jsonl.lines() {
		assert_eq!(Line.matches("\"kind\":").count(), 1, "{Line}");
	}

	let mut Jsonl_Kinds: Vec<&str> = Rows
		.iter()
		.map(|Each| Each["kind"].as_str().expect("jsonl kind"))
		.collect();

	let mut Expected_Jsonl_Kinds = vec![
		"cache",
		"cache-shard",
		"certificate",
		"certificate-outcome",
		"certificate-row",
		"documentation",
		"documentation-why",
		"fact-scan",
		"fanout",
		"outcome-stage",
		"package",
		"package-why",
		"package-why",
		"pipeline",
		"pipeline-certificate-cache",
		"pipeline-certificate-cache-row",
		"pipeline-certificate-collector",
		"pipeline-certificate-collector-row",
		"pipeline-certificate-outcome",
		"pipeline-certificate-outcome",
		"pipeline-certificate-outcomes",
		"pipeline-savings",
		"pipeline-shard-outcome",
		"pipeline-shard-provenance",
		"pipeline-shard-root",
		"pipeline-verification-prune",
		"pipeline-verification-prune-namespace",
		"scan",
		"selection",
		"shard-provenance",
		"shard-root",
		"stage",
		"test",
		"test-why",
		"verification",
		"verification-prune",
		"verification-prune-namespace",
		"why",
	];

	Jsonl_Kinds.sort();

	Expected_Jsonl_Kinds.sort();

	assert_eq!(Jsonl_Kinds, Expected_Jsonl_Kinds);

	for Kind in [
		"stage",
		"why",
		"cache",
		"fact-scan",
		"scan",
		"documentation",
		"package",
		"selection",
		"verification",
		"test",
		"shard-provenance",
		"verification-prune",
		"pipeline",
		"pipeline-savings",
		"pipeline-verification-prune",
		"pipeline-shard-provenance",
		"pipeline-certificate-outcomes",
	] {
		assert_eq!(
			Rows.iter().filter(|Each| Each["kind"] == Kind).count(),
			1,
			"{Kind}"
		);
	}

	for (Kind, Expected) in [
		("cache-shard", 1),
		("documentation-why", 1),
		("package-why", 2),
		("test-why", 1),
		("outcome-stage", 1),
		("shard-root", 1),
		("certificate-row", 1),
		("verification-prune-namespace", 1),
		("pipeline-verification-prune-namespace", 1),
		("pipeline-shard-root", 1),
		("pipeline-shard-outcome", 1),
		("pipeline-certificate-outcome", 2),
		("pipeline-certificate-cache", 1),
		("pipeline-certificate-cache-row", 1),
		("pipeline-certificate-collector", 1),
		("pipeline-certificate-collector-row", 1),
	] {
		assert_eq!(
			Rows.iter().filter(|Each| Each["kind"] == Kind).count(),
			Expected,
			"{Kind}"
		);
	}

	let Cache_Shard = Rows
		.iter()
		.find(|Each| Each["kind"] == "cache-shard")
		.expect("cache-shard line");

	assert_eq!(Cache_Shard["Label"], "contract");

	let Documentation_Why_Line = Rows
		.iter()
		.find(|Each| Each["kind"] == "documentation-why")
		.expect("documentation-why line");

	assert_eq!(Documentation_Why_Line["reason"], "cold");

	let Test_Why = Rows
		.iter()
		.find(|Each| Each["kind"] == "test-why")
		.expect("test-why line");

	assert_eq!(Test_Why["count"], 2);

	let Outcome_Stage = Rows
		.iter()
		.find(|Each| Each["kind"] == "outcome-stage")
		.expect("outcome-stage line");

	assert_eq!(Outcome_Stage["Stage"], "Maintain.Gate");

	let Shard_Root = Rows
		.iter()
		.find(|Each| Each["kind"] == "shard-root")
		.expect("shard-root line");

	assert_eq!(Shard_Root["Root"], "root-abc");

	let Certificate_Row = Rows
		.iter()
		.find(|Each| Each["kind"] == "certificate-row")
		.expect("certificate-row line");

	assert_eq!(Certificate_Row["Name"], "cert");

	let Stage_Line =
		Rows.iter().find(|Each| Each["kind"] == "stage").expect("stage line");

	assert_eq!(Stage_Line["Changed"], 1);

	let Why_Line =
		Rows.iter().find(|Each| Each["kind"] == "why").expect("why line");

	assert_eq!(Why_Line["reason"], "cold");

	let Test_Line =
		Rows.iter().find(|Each| Each["kind"] == "test").expect("test line");

	assert_eq!(Test_Line["Changed_Files"], 3);

	let Shard_Provenance = Rows
		.iter()
		.find(|Each| Each["kind"] == "shard-provenance")
		.expect("shard-provenance line");

	assert_eq!(Shard_Provenance["Runs"], 0);

	let Verification_Prune_Namespace = Rows
		.iter()
		.find(|Each| Each["kind"] == "verification-prune-namespace")
		.expect("verification-prune-namespace line");

	assert_eq!(Verification_Prune_Namespace["Namespace"], "maintain-test");

	assert_eq!(Verification_Prune_Namespace["Scanned"], 4);

	let Pipeline_Prune_Namespace = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-verification-prune-namespace")
		.expect("pipeline-verification-prune-namespace line");

	assert_eq!(Pipeline_Prune_Namespace["Namespace"], "maintain-regenerate");

	assert_eq!(Pipeline_Prune_Namespace["Pruned"], 1);

	let Pipeline_Shard_Root = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-shard-root")
		.expect("pipeline-shard-root line");

	assert_eq!(Pipeline_Shard_Root["shard"], "Contract");

	assert_eq!(Pipeline_Shard_Root["root"], "root-abc");

	let Pipeline_Shard_Outcome = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-shard-outcome")
		.expect("pipeline-shard-outcome line");

	assert_eq!(Pipeline_Shard_Outcome["name"], "Contract");

	assert_eq!(Pipeline_Shard_Outcome["input_digest"], "shard-in");

	assert_eq!(Pipeline_Shard_Outcome["configuration_digest"], "shard-config");

	let Pipeline_Certificate_Outcomes: Vec<&serde_json::Value> = Rows
		.iter()
		.filter(|Each| Each["kind"] == "pipeline-certificate-outcome")
		.collect();

	assert_eq!(Pipeline_Certificate_Outcomes.len(), 2);

	assert_eq!(Pipeline_Certificate_Outcomes[0]["name"], "cert");

	assert_eq!(
		Pipeline_Certificate_Outcomes[0]["configuration_digest"],
		"cert-config"
	);

	assert_eq!(Pipeline_Certificate_Outcomes[0]["output_digest"], "cert-out");

	let Pipeline_Certificate_Cache = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-certificate-cache")
		.expect("pipeline-certificate-cache line");

	assert_eq!(Pipeline_Certificate_Cache["Hits"], 1);

	let Pipeline_Certificate_Cache_Row = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-certificate-cache-row")
		.expect("pipeline-certificate-cache-row line");

	assert_eq!(Pipeline_Certificate_Cache_Row["Name"], "cert");

	let Pipeline_Certificate_Collector = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-certificate-collector")
		.expect("pipeline-certificate-collector line");

	assert_eq!(Pipeline_Certificate_Collector["Recorded"], 1);

	let Pipeline_Certificate_Collector_Row = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-certificate-collector-row")
		.expect("pipeline-certificate-collector-row line");

	assert_eq!(Pipeline_Certificate_Collector_Row["Name"], "cert");

	let Package_Why_Lines: Vec<&serde_json::Value> =
		Rows.iter().filter(|Each| Each["kind"] == "package-why").collect();

	assert_eq!(Package_Why_Lines[0]["phase"], "copy");

	assert_eq!(Package_Why_Lines[0]["reason"], "input-changed");

	assert_eq!(Package_Why_Lines[1]["phase"], "stage");

	assert_eq!(Package_Why_Lines[1]["reason"], "cold");

	assert!(!Jsonl.contains("\"kind\":\"budget\""));
}
