//! # Performance: portable relative budgets, trace extraction and regression gate
//!
//! ## Contract
//!
//! - `Catalog_Covers_Every_Dimension_With_Relative_Tolerances`: the catalog is
//!   structurally valid, unique and covers every performance dimension with
//!   positive basis-point tolerances and sample floors.
//! - `Evaluate_Fails_Only_On_Meaningful_Regression`: within/improved and
//!   insufficient-sample rows pass; a regression beyond the row tolerance
//!   fails naming the benchmark and ratio; zero baselines are incomparable.
//! - `Report_Round_Trips_Through_Hosted_Stage_Budget`: the structured report
//!   renders, parses and rejects a foreign schema.
//! - `Stage_Trace_Round_Trips_Through_Hosted_Stage`: stage trace JSONL
//!   round-trips and malformed lines are refused.
//! - `Scenario_Step_Extraction_Reads_Passing_Report`: passing scenario reports
//!   yield matching step durations; failed reports and missing steps are
//!   refused.
//! - `Extension_Host_Log_Extraction_Computes_Max_Activation`: the existing
//!   segment parser yields the maximum activation latency from host start.
//! - `Gate_Validates_Catalog_And_Fails_Only_On_Regression`: missing recorded
//!   reports pass, malformed reports fail and recorded regressions fail.
//! - `MUST` write only temporary directories, never `Target` or the repository.

#[test]
fn Catalog_Covers_Every_Dimension_With_Relative_Tolerances() {
	assert!(LibraryMaintain::Performance::Catalog::Validate().is_empty());

	let Rows = LibraryMaintain::Performance::Catalog::Rows();

	for Dimension in LibraryMaintain::Performance::Model::Dimension::All() {
		assert!(
			Rows.iter().any(|Each| Each.Dimension == Dimension),
			"dimension {} has a benchmark row",
			Dimension.As_Str()
		);
	}

	for Row in Rows {
		assert!(Row.Regression_Basis_Points > 0);

		assert!(Row.Improvement_Basis_Points > 0);

		assert!(Row.Minimum_Samples >= 1);
	}

	assert!(LibraryMaintain::Performance::Catalog::Find("size.generated").is_some());

	assert!(LibraryMaintain::Performance::Catalog::Find("size.bundle").is_some());
}

#[test]
fn Evaluate_Fails_Only_On_Meaningful_Regression() {
	use std::collections::BTreeMap;

	let Rows = LibraryMaintain::Performance::Catalog::Rows();

	let mut Baseline = BTreeMap::new();

	Baseline.insert(String::from("build.warm"), vec![100, 100, 100]);

	let mut Within = BTreeMap::new();

	Within.insert(String::from("build.warm"), vec![105, 106, 107]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Within,
			&BTreeMap::new(),
		),
	);

	assert!(LibraryMaintain::Performance::Evaluate::Check(&Report).is_ok());

	let mut Short = BTreeMap::new();

	Short.insert(String::from("build.warm"), vec![500, 500]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Short,
			&BTreeMap::new(),
		),
	);

	assert!(LibraryMaintain::Performance::Evaluate::Check(&Report).is_ok());

	let mut Regressed = BTreeMap::new();

	Regressed.insert(String::from("build.warm"), vec![130, 130, 130]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BTreeMap::new(),
		),
	);

	let Error = LibraryMaintain::Performance::Evaluate::Check(&Report)
		.expect_err("regression fails");

	assert!(Error.contains("build.warm"));

	assert!(Error.contains("13000bp"));

	let mut Zero = BTreeMap::new();

	Zero.insert(String::from("build.warm"), vec![0, 0, 0]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Zero,
			&BTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BTreeMap::new(),
		),
	);

	assert!(LibraryMaintain::Performance::Evaluate::Check(&Report).is_ok());
}

#[test]
fn Report_Round_Trips_Through_Hosted_Stage_Budget() {
	let Report = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark:String::from("build.warm"),

			Dimension:String::from("warm-build"),

			Unit:String::from("milliseconds"),

			Values:vec![10, 20, 30],

			Source:String::from("trace.jsonl"),
		}],
		Vec::new(),
	);

	let Text = Report.Render_JSON();

	let Parsed = Hosted::Stage::Budget::Report::Parse_JSON(&Text)
		.expect("report parses");

	assert_eq!(Parsed, Report);

	let Foreign = Text.replace("land.performance.report/1", "land.foreign/1");

	assert!(Hosted::Stage::Budget::Report::Parse_JSON(&Foreign).is_err());
}

#[test]
fn Stage_Trace_Round_Trips_Through_Hosted_Stage() {
	let Record = Hosted::Stage::Record::From(
		"Maintain.Test",
		"Test.Owner",
		Hosted::Stage::Measured {
			Start_Millis:1,
			End_Millis:2,
			Wall_Millis:1,
			CPU_Millis:Some(1),
			Peak_Memory_Bytes:Some(1024),
		},
		Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Cold,
		),
	);

	let Text = Hosted::Stage::Render_Trace(&[Record.clone()]);

	let Parsed = Hosted::Stage::Parse_Trace(&Text).expect("trace parses");

	assert_eq!(Parsed, vec![Record.clone()]);

	let Mixed = format!("warning: cargo diagnostic\n{Text}\n");

	assert_eq!(
		Hosted::Stage::Parse_Trace(&Mixed).expect("mixed trace parses"),
		vec![Record]
	);

	assert!(
		Hosted::Stage::Parse_Trace("not-json")
			.expect("diagnostic line ignored")
			.is_empty()
	);

	assert!(Hosted::Stage::Parse_Trace("{\"Stage\":").is_err());
}

#[test]
fn Scenario_Step_Extraction_Reads_Passing_Report() {
	let Root = Temporary("scenario");

	let Path = Root.join("report.json");

	let Text = serde_json::json!({
		"schema":"land.scenario-runner.report/1",
		"runner":"1.0.0",
		"generatedAt":"2026-12-29T00:00:00.000Z",
		"startedAt":null,
		"finishedAt":null,
		"elapsedMilliseconds":100,
		"verdict":"PASS",
		"scenario":null,
		"metadata":{},
		"results":[
			{"id":"ipc-round-trip-1","area":null,"title":"one","status":"PASS","durationMilliseconds":12,"detail":null},
			{"id":"ipc-round-trip-2","area":null,"title":"two","status":"PASS","durationMilliseconds":18,"detail":null},
			{"id":"startup","area":null,"title":"launch","status":"PASS","durationMilliseconds":500,"detail":null}
		],
		"summary":{"total":3,"passed":3,"failed":0,"warned":0,"skipped":0,"errored":0}
	}).to_string();

	Hosted::File::WriteAtomic::Fn(&Path, &Text).expect("write scenario report");

	let Row = LibraryMaintain::Performance::Catalog::Find("ipc.round-trip")
		.expect("ipc benchmark");

	let Values = LibraryMaintain::Performance::Trace::Collect(
		&Root,
		Row,
		Some(&Path),
	)
	.expect("collect ipc samples");

	assert_eq!(Values, vec![12, 18]);

	let Startup = LibraryMaintain::Performance::Catalog::Find("startup.packaged")
		.expect("startup benchmark");

	let Values = LibraryMaintain::Performance::Trace::Collect(
		&Root,
		Startup,
		Some(&Path),
	)
	.expect("collect startup samples");

	assert_eq!(Values, vec![500]);

	let Failed = Text.replace("\"verdict\":\"PASS\"", "\"verdict\":\"FAIL\"");

	Hosted::File::WriteAtomic::Fn(&Path, &Failed).expect("write failed report");

	assert!(LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path)).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Extension_Host_Log_Extraction_Computes_Max_Activation() {
	let Root = Temporary("log");

	let Path = Root.join("exthost.log");

	let Text = concat!(
		"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",
		"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
		"2026-12-29 21:00:00.750 [info] ExtensionService#_doActivateExtension vscode.npm, startup: true, activationEvent: '*'\n"
	);

	Hosted::File::WriteAtomic::Fn(&Path, Text).expect("write log");

	let Row = LibraryMaintain::Performance::Catalog::Find("activation.extension-host")
		.expect("activation benchmark");

	let Values = LibraryMaintain::Performance::Trace::Collect(
		&Root,
		Row,
		Some(&Path),
	)
	.expect("collect activation samples");

	assert_eq!(Values, vec![750]);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Gate_Validates_Catalog_And_Fails_Only_On_Regression() {
	let Root = Temporary("gate");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	let Baseline = Hosted::Stage::Budget::Report::New(
		vec![Hosted::Stage::Budget::Sample {
			Benchmark:String::from("build.warm"),

			Dimension:String::from("warm-build"),

			Unit:String::from("milliseconds"),

			Values:vec![100, 100, 100],

			Source:String::from("baseline"),
		}],
		Vec::new(),
		Vec::new(),
	);

	LibraryMaintain::Performance::Store::Write(
		&Root,
		LibraryMaintain::Performance::Contract::Baseline_Name,
		&Baseline,
	)
	.expect("write baseline");

	let Within = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark:String::from("build.warm"),

			Dimension:String::from("warm-build"),

			Unit:String::from("milliseconds"),

			Values:vec![105, 105, 105],

			Source:String::from("current"),
		}],
		Vec::new(),
	);

	LibraryMaintain::Performance::Store::Write(
		&Root,
		LibraryMaintain::Performance::Contract::Report_Name,
		&Within,
	)
	.expect("write within report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	let Regressed = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark:String::from("build.warm"),

			Dimension:String::from("warm-build"),

			Unit:String::from("milliseconds"),

			Values:vec![130, 130, 130],

			Source:String::from("current"),
		}],
		Vec::new(),
	);

	LibraryMaintain::Performance::Store::Write(
		&Root,
		LibraryMaintain::Performance::Contract::Report_Name,
		&Regressed,
	)
	.expect("write regressed report");

	let Error = LibraryMaintain::Performance::Gate::Check(&Root)
		.expect_err("regression fails gate");

	assert!(Error.contains("build.warm"));

	let Manager = LibraryMaintain::Performance::Store::Manager(&Root);

	let Key = LibraryMaintain::Performance::Store::Key(
		LibraryMaintain::Performance::Contract::Report_Name,
	)
	.expect("report key");

	let Entry_Path = Manager.Root().join(Key.Relative_Path());

	Hosted::File::WriteAtomic::Fn(&Entry_Path, "{broken").expect("write corrupt report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

fn Temporary(Name:&str) -> std::path::PathBuf {
	static NEXT:std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

	let Base = std::env::temp_dir().join(format!(
		"land-performance-{Name}-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Base);

	std::fs::create_dir_all(&Base).expect("create temporary root");

	Base
}
