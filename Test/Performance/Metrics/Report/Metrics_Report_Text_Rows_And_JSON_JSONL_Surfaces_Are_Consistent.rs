//! # Test::Performance::Metrics::Report::Metrics_Report_Text_Rows_And_JSON_JSONL_Surfaces_Are_Consistent: report text rows, JSON and JSONL surfaces stay consistent.

/// Report text rows, JSON and JSONL surfaces stay consistent.
#[test]
fn Metrics_Report_Text_Rows_And_JSON_JSONL_Surfaces_Are_Consistent() {
	use LibraryMaintain::Performance::{Command, Metrics};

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

	Closure.Owners.push(String::from("Maintain"));

	Closure.Stages.push(String::from("gate"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: vec![LibraryMaintain::Build::Pipeline::Stage_Outcome {
			Stage: LibraryMaintain::Build::Pipeline::Stage::Gate,

			ID: LibraryMaintain::Build::Pipeline::Stage::Gate.ID().to_string(),

			Status: LibraryMaintain::Build::Pipeline::Status::Ran,

			Cache: Some(Hosted::Stage::Cache_Status::Uncached),

			Why: Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

			Changed: true,

			Detail: String::from("ok"),
		}],

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: Some(Closure),

		Shard_Provenance: Some(serde_json::json!({
			"certificate_cache": null,
			"certificate_outcomes": [],
			"shard_outcomes": [],
			"shards": [],
		})),

		Certificate_Outcomes: Some(serde_json::json!({
			"collector": null,
			"outcomes": [],
		})),
	};

	let Report = Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
		Cache_Layout: vec![Metrics::Cache::Layout::Struct {
			Kind: String::from("stage-cache"),

			Present: true,

			Entries: 2,

			Objects: 1,

			Total_Bytes: 180,

			Collects: 3,

			Last_Corrupt_Removed: 1,

			..Default::default()
		}],

		Documentation: Some(::PerformanceDocumentation::Row {
			Template_Card_Misses: 2,

			Manual_Page_Misses: 3,

			Publish_Repairs: 4,

			Reused_Cards: 5,

			Rendered_Pages: 6,

			..Default::default()
		}),

		Package: Some(Metrics::Package::Row {
			Copy_Misses: 2,

			Stage_Misses: 1,

			Reused: 3,

			Copied: 4,

			Copied_Bytes: 100,

			Copy_Wall_Millis: 10,

			Stage_Wall_Millis: 20,

			..Default::default()
		}),

		Execution: Some(Metrics::Execution::Row::Struct {
			Tracked: 2,

			Direct: 3,

			Normal: Metrics::Execution::Lane::Struct {
				Capacity: 4,

				Active: 1,

				Submitted: 5,

				Completed: 4,

				Rejected: 1,

				..Default::default()
			},

			..Default::default()
		}),

		Pipeline: Some(Metrics::Pipeline::Row::Struct::From_Report(&Pipeline)),

		..Default::default()
	});

	let Doc_Line = Command::Documentation_Row_Text(
		Report.Documentation.as_ref().expect("documentation row"),
	);

	assert!(Doc_Line.starts_with("  documentation: "));

	assert!(Doc_Line.contains("template_card_misses=2"), "{Doc_Line}");

	assert!(Doc_Line.contains("manual_page_misses=3"), "{Doc_Line}");

	assert!(Doc_Line.contains("publish_repairs=4"), "{Doc_Line}");

	assert!(Doc_Line.contains("reused_cards=5"), "{Doc_Line}");

	assert!(Doc_Line.contains("rendered_pages=6"), "{Doc_Line}");

	let Package_Line = Command::Package_Row_Text(
		Report.Package.as_ref().expect("package row"),
	);

	assert!(Package_Line.starts_with("  package: "));

	assert!(Package_Line.contains("copy_misses=2"), "{Package_Line}");

	assert!(Package_Line.contains("stage_misses=1"), "{Package_Line}");

	assert!(Package_Line.contains("copied_bytes=100"), "{Package_Line}");

	assert!(Package_Line.contains("copy_wall=10ms"), "{Package_Line}");

	assert!(Package_Line.contains("stage_wall=20ms"), "{Package_Line}");

	let Layout_Line = Command::Cache_Layout_Row_Text(&Report.Cache_Layout[0]);

	assert!(Layout_Line.starts_with("  cache-layout: "));

	assert!(Layout_Line.contains("kind=stage-cache"), "{Layout_Line}");

	assert!(Layout_Line.contains("namespace=-"), "{Layout_Line}");

	assert!(Layout_Line.contains("limits_prefix=-"), "{Layout_Line}");

	assert!(Layout_Line.contains("entries=2"), "{Layout_Line}");

	assert!(Layout_Line.contains("total_bytes=180"), "{Layout_Line}");

	assert!(Layout_Line.contains("collects=3"), "{Layout_Line}");

	assert!(Layout_Line.contains("last_corrupt_removed=1"), "{Layout_Line}");

	let Execution_Line = Command::Execution_Row_Text(
		Report.Execution.as_ref().expect("execution row"),
	);

	assert!(Execution_Line.starts_with("  execution: "));

	assert!(Execution_Line.contains("tracked=2"), "{Execution_Line}");

	assert!(Execution_Line.contains("direct=3"), "{Execution_Line}");

	assert!(Execution_Line.contains("normal_capacity=4"), "{Execution_Line}");

	assert!(Execution_Line.contains("normal_submitted=5"), "{Execution_Line}");

	assert!(Execution_Line.contains("normal_rejected=1"), "{Execution_Line}");

	assert!(
		Execution_Line.contains("interactive_capacity=0"),
		"{Execution_Line}"
	);

	let Row = Report.Pipeline.as_ref().expect("pipeline row");

	let Detail = Command::Pipeline_Row_Detail_Text(Row);

	assert_eq!(Detail, Command::Pipeline_Row_Detail_Text(Row));

	assert_eq!(Detail.len(), 3);

	assert_eq!(
		Detail[0],
		"  pipeline: selection=regenerate passed=true bypass=false summary=stages=1 ran=1 resumed=0 failed=0"
	);

	assert_eq!(
		Detail[1],
		"  pipeline-savings: stages=1 ran=1 resumed=0 failed=0 hits=0 misses=0 repairs=0 skips=0 uncached=1"
	);

	assert!(Detail[2].starts_with("    pipeline-stage gate "), "{}", Detail[2]);

	assert!(Detail[2].contains("status=ran"), "{}", Detail[2]);

	assert!(Detail[2].contains("cache=uncached"), "{}", Detail[2]);

	assert!(Detail[2].contains("why=cache-disabled"), "{}", Detail[2]);

	assert!(Detail[2].contains("changed=true detail=ok"), "{}", Detail[2]);

	let Lines = Command::Pipeline_Row_Text(Row);

	assert_eq!(Lines, Command::Pipeline_Row_Text(Row));

	assert_eq!(Lines.len(), 4);

	assert!(Lines[0].starts_with("  pipeline-impact: mode=full"));

	assert!(Lines[1].starts_with("  pipeline-verification-prune: scanned=5"));

	assert_eq!(
		Lines[2],
		"  pipeline-shard-provenance: roots=0 shard_outcomes=0 certificate_outcomes=0 certificate_cache=false"
	);

	assert_eq!(
		Lines[3],
		"  pipeline-certificate-outcomes: rows=0 collector=false"
	);

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("metrics json");

	assert_eq!(Json["Documentation"]["Template_Card_Misses"], 2);

	assert_eq!(Json["Package"]["Copy_Misses"], 2);

	assert_eq!(Json["Execution"]["Tracked"], 2);

	assert_eq!(Json["Cache_Layout"][0]["Kind"], "stage-cache");

	assert_eq!(Json["Pipeline"]["Impact"]["Mode"], "full");

	assert_eq!(Json["Pipeline"]["Impact"]["Stages"], 1);

	assert!(Json["Pipeline"]["Shard_Provenance"]["shards"].is_array());

	assert!(Json["Pipeline"]["Certificate_Outcomes"]["outcomes"].is_array());

	let Jsonl = Metrics::Render::JSONL::Fn(&Report);

	let Rows: Vec<serde_json::Value> = Jsonl
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("metrics jsonl line"))
		.collect();

	for Kind in [
		"cache-layout",
		"documentation",
		"package",
		"execution",
		"pipeline",
		"pipeline-stage",
	] {
		assert_eq!(
			Rows.iter().filter(|Each| Each["kind"] == Kind).count(),
			1,
			"{Kind}"
		);
	}

	let Pipeline_Savings = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-savings")
		.expect("pipeline-savings line");

	assert_eq!(Pipeline_Savings["stages"], 1);

	assert_eq!(Pipeline_Savings["ran"], 1);

	assert_eq!(Pipeline_Savings["uncached"], 1);

	for Kind in [
		"pipeline-impact",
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

	for Kind in [
		"verification-prune-namespace",
		"pipeline-verification-prune-namespace",
		"pipeline-shard-root",
		"pipeline-shard-outcome",
		"pipeline-certificate-outcome",
		"pipeline-certificate-cache",
		"pipeline-certificate-cache-row",
		"pipeline-certificate-collector",
		"pipeline-certificate-collector-row",
	] {
		assert_eq!(
			Rows.iter().filter(|Each| Each["kind"] == Kind).count(),
			0,
			"{Kind}"
		);
	}

	let Pipeline_Impact = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-impact")
		.expect("pipeline-impact line");

	assert_eq!(Pipeline_Impact["Mode"], "full");

	assert_eq!(Pipeline_Impact["Stages"], 1);

	let Pipeline_Prune = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-verification-prune")
		.expect("pipeline-verification-prune line");

	assert_eq!(Pipeline_Prune["Scanned"], 5);

	assert_eq!(Pipeline_Prune["Pruned"], 2);

	let Pipeline_Shard = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-shard-provenance")
		.expect("pipeline-shard-provenance line");

	assert!(Pipeline_Shard["shard_provenance"]["shards"].is_array());

	let Pipeline_Certificate = Rows
		.iter()
		.find(|Each| Each["kind"] == "pipeline-certificate-outcomes")
		.expect("pipeline-certificate-outcomes line");

	assert!(
		Pipeline_Certificate["certificate_outcomes"]["outcomes"].is_array()
	);

	assert!(!Jsonl.contains("\"kind\":\"budget\""));

	let Trace = Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	let Trace_Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Trace))
			.expect("trace json");

	assert!(Trace_Json["Selection"].is_null());

	assert!(Trace_Json["Pipeline"].is_null());

	let Trace_Jsonl = Metrics::Render::JSONL::Fn(&Trace);

	assert!(!Trace_Jsonl.contains("\"kind\":\"selection\""));

	assert!(!Trace_Jsonl.contains("\"kind\":\"pipeline\""));

	assert!(!Trace_Jsonl.contains("\"kind\":\"documentation\""));

	assert!(!Trace_Jsonl.contains("\"kind\":\"package\""));

	assert!(!Trace_Jsonl.contains("\"kind\":\"execution\""));

	assert!(!Trace_Jsonl.contains("\"kind\":\"cache-layout\""));

	for Kind in [
		"cache-shard",
		"documentation-why",
		"package-why",
		"test-why",
		"outcome-stage",
		"shard-root",
		"certificate-row",
		"pipeline-savings",
		"pipeline-impact",
		"pipeline-verification-prune",
		"pipeline-shard-provenance",
		"pipeline-certificate-outcomes",
	] {
		assert!(
			!Trace_Jsonl.contains(&format!("\"kind\":\"{Kind}\"")),
			"{Kind}"
		);
	}

	assert!(
		Command::Pipeline_Row_Text(&Metrics::Pipeline::Row::Struct::default())
			.is_empty()
	);
}
