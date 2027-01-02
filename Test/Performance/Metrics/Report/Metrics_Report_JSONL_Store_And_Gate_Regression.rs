//! # Test::Performance::Metrics::Report::Metrics_Report_JSONL_Store_And_Gate_Regression: the metrics report JSONL store round-trips and the gate fails only on a recorded regression.

/// The metrics report JSONL store round-trips and the gate fails only on a recorded regression.
#[test]
fn Metrics_Report_JSONL_Store_And_Gate_Regression() {
	use LibraryMaintain::Performance::Metrics;

	let Root = Temporary("metrics");

	let Record = |Wall: u64| {
		Hosted::Stage::Record {
			Stage: String::from("Maintain.Gate"),

			Owner: String::from(
				"Element/Maintain/Configuration/Source/Gate.rs",
			),

			Timestamp_Millis: 0,

			Wall_Millis: Wall,

			CPU_Millis: None,

			Peak_Memory_Bytes: None,

			Input_Digest: None,

			Output_Digest: None,

			Cache: Hosted::Stage::Cache_Status::Miss,

			Why_Rebuilt: Hosted::Stage::Why_Rebuilt::Input_Changed,

			Changed: false,

			Success: true,
		}
	};

	let Build = |Wall: u64| {
		Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
			Stages: vec![Record(Wall)],

			..Default::default()
		})
	};

	assert!(Metrics::Budget::Validate::Fn().is_empty());

	assert!(Metrics::Budget::Rows::Fn().iter().all(|Each| {
		Each.Regression_Basis_Points > 0 && Each.Improvement_Basis_Points > 0
	}));

	let Baseline = Build(100);

	let Within = Build(110);

	let Regressed = Build(200);

	let JSONL = Metrics::Render::JSONL::Fn(&Within);

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"stage\"")));

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"why\"")));

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"fanout\"")));

	Metrics::Store::Report::Write(&Root, &Within)
		.expect("write metrics report");

	Metrics::Store::Baseline::Write(&Root, &Baseline)
		.expect("write metrics baseline");

	assert!(Metrics::Store::Report::Read(&Root).unwrap().is_some());

	assert!(Metrics::Store::Baseline::Read(&Root).unwrap().is_some());

	assert_eq!(
		Metrics::Store::Report::Read(&Root).unwrap().expect("stored report"),
		Within
	);

	assert_eq!(
		Metrics::Store::Baseline::Read(&Root)
			.unwrap()
			.expect("stored baseline"),
		Baseline
	);

	assert!(Metrics::Check::Fn(&Root).is_ok());

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	Metrics::Store::Report::Write(&Root, &Regressed)
		.expect("write regressed metrics report");

	let Error = LibraryMaintain::Performance::Gate::Check(&Root)
		.expect_err("metrics regression fails gate");

	assert!(Error.contains("stage.rebuild-wall-millis"), "{Error}");

	let Direct = Metrics::Check::Fn(&Root)
		.expect_err("direct metrics check fails on regression");

	assert!(Direct.contains("stage.rebuild-wall-millis"), "{Direct}");

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
