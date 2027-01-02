//! # Test::Performance::Metrics::Sample::Metrics_Process_Sample_Reads_SidePass_Shared_Summary: the Rest-owned side-pass cache summary is read through Sample::Process, projected into the Side_Pass row and emitted as a side-pass JSONL line.

/// The Rest-owned side-pass cache summary is read through Sample::Process, projected into the Side_Pass row and emitted as a side-pass JSONL line.
#[test]
fn Metrics_Process_Sample_Reads_SidePass_Shared_Summary() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let Holder = Rest::CLI::Run::Inspect::Fact::SidePassCache::Shared();

	Holder.Clear();

	assert!(Metrics::Sample::Process::Fn(None, None).Side_Pass.is_none());

	let Summary = Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary {
		Hits: 5,

		Misses: 3,

		Derived: 3,

		Published: 2,

		Pruned: 4,
	};

	Holder.Record(&Summary);

	let Sample = Metrics::Sample::Process::Fn(None, None);

	let Row = Sample.Side_Pass.as_ref().expect("side-pass snapshot");

	assert_eq!(Row.Hits, 5);

	assert_eq!(Row.Misses, 3);

	assert_eq!(Row.Derived, 3);

	assert_eq!(Row.Published, 2);

	assert_eq!(Row.Pruned, 4);

	let Report = Metrics::Build::Fn(&Sample);

	let Side_Pass = Report.Side_Pass.as_ref().expect("side-pass row");

	assert_eq!(Side_Pass.Hits, 5);

	assert_eq!(Side_Pass.Pruned, 4);

	let JSON = Metrics::Render::JSON::Fn(&Report);

	assert_eq!(JSON, Metrics::Render::JSON::Fn(&Report));

	let Parsed: serde_json::Value =
		serde_json::from_str(&JSON).expect("metrics json");

	assert_eq!(Parsed["Side_Pass"]["Hits"], 5);

	assert_eq!(Parsed["Side_Pass"]["Misses"], 3);

	assert_eq!(Parsed["Side_Pass"]["Derived"], 3);

	assert_eq!(Parsed["Side_Pass"]["Published"], 2);

	assert_eq!(Parsed["Side_Pass"]["Pruned"], 4);

	let Round: Metrics::Report::Row::Struct =
		serde_json::from_str(&JSON).expect("metrics round trip");

	assert_eq!(Round, Report);

	let Text = Command::Report_Text(&Report);

	assert!(Text.contains(
		"  side-pass-cache: hits=5 misses=3 derived=3 published=2 pruned=4\n"
	));

	let JSONL = Metrics::Render::JSONL::Fn(&Report);

	assert!(JSONL.lines().any(|Line| Line.contains("\"kind\":\"side-pass\"")));

	let Rows: Vec<serde_json::Value> = JSONL
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("metrics jsonl line"))
		.collect();

	let Side_Pass_Line = Rows
		.iter()
		.find(|Each| Each["kind"] == "side-pass")
		.expect("side-pass line");

	assert_eq!(Side_Pass_Line["Hits"], 5);

	assert_eq!(Side_Pass_Line["Misses"], 3);

	assert_eq!(Side_Pass_Line["Derived"], 3);

	assert_eq!(Side_Pass_Line["Published"], 2);

	assert_eq!(Side_Pass_Line["Pruned"], 4);

	Holder.Clear();
}
