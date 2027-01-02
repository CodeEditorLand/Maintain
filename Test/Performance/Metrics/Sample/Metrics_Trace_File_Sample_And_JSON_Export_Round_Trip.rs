//! # Test::Performance::Metrics::Sample::Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip: a trace file sample exports JSON and round-trips.

/// A trace file sample exports JSON and round-trips.
#[test]
fn Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let Root = Temporary("metrics-trace");

	let Trace = Root.join("trace.jsonl");

	let Records = vec![Hosted::Stage::Record {
		Stage: String::from("Maintain.Documentation.Render"),

		Owner: String::from(
			"Element/Maintain/Configuration/Source/Documentation/Render.rs",
		),

		Timestamp_Millis: 0,

		Wall_Millis: 25,

		CPU_Millis: None,

		Peak_Memory_Bytes: None,

		Input_Digest: None,

		Output_Digest: None,

		Cache: Hosted::Stage::Cache_Status::Miss,

		Why_Rebuilt: Hosted::Stage::Why_Rebuilt::Cold,

		Changed: false,

		Success: true,
	}];

	Hosted::Stage::Write_Trace(&Trace, &Records).expect("write trace");

	let Sample = Metrics::Sample::Traces::From_Traces(&[Trace])
		.expect("sample from trace");

	assert_eq!(Sample.Stages.len(), 1);

	assert!(Sample.Selection.is_none());

	assert!(Sample.Pipeline.is_none());

	assert!(Sample.Verification_Prune.is_none());

	let Report = Metrics::Build::Fn(&Sample);

	assert_eq!(Report.Stages.len(), 1);

	assert_eq!(Report.Stages[0].Stage, "Maintain.Documentation.Render");

	let Documentation = Report
		.Documentation
		.as_ref()
		.expect("documentation stage folded into documentation row");

	assert_eq!(Documentation.Documentation_Misses, 1);

	assert_eq!(Documentation.Why.len(), 1);

	assert_eq!(Documentation.Why[0].Reason, "cold");

	assert_eq!(Documentation.Why[0].Count, 1);

	let JSON = Metrics::Render::JSON::Fn(&Report);

	assert!(JSON.ends_with('\n'));

	assert!(JSON.contains("\"Schema\": \"land.performance.metrics/1\""));

	let Parsed: serde_json::Value =
		serde_json::from_str(&JSON).expect("metrics json");

	assert!(Parsed["Selection"].is_null());

	assert!(Parsed["Pipeline"].is_null());

	assert!(Parsed["Verification_Prune"].is_null());

	assert_eq!(Parsed["Documentation"]["Documentation_Misses"], 1);

	assert_eq!(Parsed["Documentation"]["Why"][0]["Reason"], "cold");

	assert_eq!(Parsed["Documentation"]["Why"][0]["Count"], 1);

	let Round: Metrics::Report::Row::Struct =
		serde_json::from_str(&JSON).expect("metrics round trip");

	assert_eq!(Round, Report);

	let Jsonl = Metrics::Render::JSONL::Fn(&Report);

	assert_eq!(Jsonl, Metrics::Render::JSONL::Fn(&Report));

	let Rows: Vec<serde_json::Value> = Jsonl
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("metrics jsonl line"))
		.collect();

	let Kinds: Vec<&str> = Rows
		.iter()
		.map(|Each| Each["kind"].as_str().expect("jsonl kind"))
		.collect();

	assert_eq!(
		Kinds,
		vec!["stage", "why", "documentation", "fanout", "documentation-why"]
	);

	assert!(!Jsonl.contains("\"kind\":\"selection\""));

	assert!(!Jsonl.contains("\"kind\":\"pipeline\""));

	assert_eq!(Rows[2]["Documentation_Misses"], 1);

	assert_eq!(Rows[4]["reason"], "cold");

	assert_eq!(Rows[4]["count"], 1);

	let Text = Command::Report_Text(&Report);

	assert_eq!(Text, Command::Report_Text(&Report));

	let Expected_Text = vec![
		"performance metrics: stages=1 owners=1 runs=1 failed=0",
		"schema: land.performance.metrics/1",
		"  Maintain.Documentation.Render [Element/Maintain/Configuration/Source/Documentation/Render.rs] runs=1 hits=0 repairs=0 misses=1 skips=0 uncached=0 failed=0 wall=25ms rebuild=25ms",
		"    stage-detail Maintain.Documentation.Render [Element/Maintain/Configuration/Source/Documentation/Render.rs] changed=0 wall_max=25ms cpu=0ms peak_memory_max=0 hit_wall=0ms rebuild_wall=25ms",
		"    stage-why reason=cold count=1",
		"  documentation: template_index_hits=0 template_index_misses=0 template_card_hits=0 template_card_misses=0 manual_tree_hits=0 manual_tree_misses=0 manual_page_hits=0 manual_page_misses=0 manual_icon_hits=0 manual_icon_misses=0 coverage_matrix_fix_hits=0 coverage_matrix_fix_misses=0 documentation_hits=0 documentation_misses=1 documentation_repairs=0 documentation_uncached=0 documentation_changed=0 documentation_failures=0 publish_hits=0 publish_misses=0 publish_repairs=0 publish_verified=0 publish_failures=0 documentation_gc_runs=0 documentation_gc_pruned=0 publish_gc_pruned=0 reused_pages=0 rendered_pages=0 reused_cards=0 rendered_cards=0 reused_icons=0 rendered_icons=0 uncached=0 changed=0",
		"    documentation-why reason=cold count=1",
	];

	let Text_Lines: Vec<&str> = Text.lines().collect();

	assert_eq!(Text_Lines, Expected_Text);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
