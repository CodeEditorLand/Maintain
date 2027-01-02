//! # Test::Performance::Metrics::Schema::Metrics_Schema_Text_And_JSON_Schema_Are_Exposed_While_JSONL_Stays_Kind_SelfDescribing: schema text and JSON schema are exposed while JSONL lines stay kind self-describing.

/// Schema text and JSON schema are exposed while JSONL lines stay kind self-describing.
#[test]
fn Metrics_Schema_Text_And_JSON_Schema_Are_Exposed_While_JSONL_Stays_Kind_SelfDescribing()
 {
	use LibraryMaintain::Performance::{Command, Metrics};

	let Report = Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	assert_eq!(
		Command::Schema_Text(&Report),
		"schema: land.performance.metrics/1"
	);

	assert_eq!(
		Command::Report_Text(&Report),
		"performance metrics: stages=0 owners=0 runs=0 failed=0\nschema: land.performance.metrics/1\n"
	);

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("metrics json");

	assert_eq!(Json["Schema"], "land.performance.metrics/1");

	assert_eq!(
		Metrics::Render::JSON::Fn(&Report),
		Metrics::Render::JSON::Fn(&Report)
	);

	let Round: Metrics::Report::Row::Struct =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Report))
			.expect("metrics round trip");

	assert_eq!(Round, Report);

	let Jsonl = Metrics::Render::JSONL::Fn(&Report);

	let Lines: Vec<&str> = Jsonl.lines().collect();

	assert_eq!(Lines.len(), 1);

	assert!(Lines[0].contains("\"kind\":\"fanout\""));

	assert!(!Jsonl.contains("\"kind\":\"schema\""));
}
