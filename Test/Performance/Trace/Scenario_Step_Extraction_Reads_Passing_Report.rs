//! # Test::Performance::Trace::Scenario_Step_Extraction_Reads_Passing_Report: passing scenario reports yield matching step durations; failed reports and missing steps are refused.

/// Passing scenario reports yield matching step durations; failed reports and missing steps are refused.
#[test]
fn Scenario_Step_Extraction_Reads_Passing_Report() {
	let Root = Temporary("scenario");

	let Path = Root.join("report.json");

	let Text = serde_json::json!({
		"elapsedMilliseconds":100,
		"finishedAt":null,
		"generatedAt":"2026-12-29T00:00:00.000Z",
		"metadata":{},
		"results":[
			{"area":null,"detail":null,"durationMilliseconds":12,"id":"ipc-round-trip-1","status":"PASS","title":"one"},
			{"area":null,"detail":null,"durationMilliseconds":18,"id":"ipc-round-trip-2","status":"PASS","title":"two"},
			{"area":null,"detail":null,"durationMilliseconds":500,"id":"startup","status":"PASS","title":"launch"}
		],
		"runner":"1.0.0",
		"scenario":null,
		"schema":"land.scenario-runner.report/1",
		"startedAt":null,
		"summary":{"errored":0,"failed":0,"passed":3,"skipped":0,"total":3,"warned":0},
		"verdict":"PASS"
	}).to_string();

	Hosted::File::Writes::WriteAtomic::Fn(&Path, &Text).expect("write scenario report");

	let Row = ::PerformanceCore::Catalog::Find("ipc.round-trip")
		.expect("ipc benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect ipc samples");

	assert_eq!(Values, vec![12, 18]);

	let Startup = ::PerformanceCore::Catalog::Find("startup.packaged")
		.expect("startup benchmark");

	let Values = LibraryMaintain::Performance::Trace::Collect(
		&Root,
		Startup,
		Some(&Path),
	)
	.expect("collect startup samples");

	assert_eq!(Values, vec![500]);

	let Failed = Text.replace("\"verdict\":\"PASS\"", "\"verdict\":\"FAIL\"");

	Hosted::File::Writes::WriteAtomic::Fn(&Path, &Failed).expect("write failed report");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
