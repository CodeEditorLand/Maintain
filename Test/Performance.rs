//! # Performance: portable relative budgets, trace extraction and regression gate
//!
//! ## Contract
//!
//! - `Catalog_Covers_Every_Dimension_With_Relative_Tolerances`: the catalog is
//!   structurally valid, unique and covers every performance dimension with
//!   positive basis-point tolerances and sample floors.
//! - `Evaluate_Fails_Only_On_Meaningful_Regression`: within/improved and
//!   insufficient-sample rows pass; a regression beyond the row tolerance fails
//!   naming the benchmark and ratio; zero baselines are incomparable.
//! - `Report_Round_Trips_Through_Hosted_Stage_Budget`: the structured report
//!   renders, parses and rejects a foreign schema.
//! - `Stage_Trace_Round_Trips_Through_Hosted_Stage`: stage trace JSONL
//!   round-trips and malformed lines are refused.
//! - `Scenario_Step_Extraction_Reads_Passing_Report`: passing scenario reports
//!   yield matching step durations; failed reports and missing steps are
//!   refused.
//! - `Extension_Host_Log_Extraction_Computes_Max_Activation`: the existing
//!   segment parser yields the maximum activation latency from host start.
//! - `Extension_Host_Log_Burst_Extraction_Computes_Star_Activation`: the
//!   activation-event extractor yields the `*` startup burst latency and
//!   refuses a log without `*` activations.
//! - `OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads`: concatenated OTLP
//!   trace payloads yield span durations and phase offsets for the startup
//!   phase rows; missing spans, broken JSON and empty payloads are refused.
//! - `Startup_Phase_Rows_Pin_Generated_Telemetry_Names`: every OTLP span name
//!   and lifecycle phase literal in the catalog matches the generated
//!   `Common::Generated::TelemetrySchema` owner.
//! - `Gate_Validates_Catalog_And_Fails_Only_On_Regression`: missing recorded
//!   reports pass, malformed reports fail and recorded regressions fail.
//! - `Metrics_Process_Sample_Reads_SidePass_Shared_Summary`: the Rest-owned
//!   side-pass cache summary (hits/misses/derived/published/pruned) is read
//!   through `Process_Sample`, projected into the report's `Side_Pass` row and
//!   emitted as a `side-pass` JSONL line.
//! - `MUST` write only temporary directories, never `Target` or the repository.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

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

	assert!(
		LibraryMaintain::Performance::Catalog::Find("size.generated").is_some()
	);

	assert!(
		LibraryMaintain::Performance::Catalog::Find("size.bundle").is_some()
	);
}

#[test]
fn Evaluate_Fails_Only_On_Meaningful_Regression() {
	let Rows = LibraryMaintain::Performance::Catalog::Rows();

	let mut Baseline = BBTreeMap::new();

	Baseline.insert(String::from("build.warm"), vec![100, 100, 100]);

	let mut Within = BBTreeMap::new();

	Within.insert(String::from("build.warm"), vec![105, 106, 107]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Within,
			&BBTreeMap::new(),
		),
	);

	assert!(LibraryMaintain::Performance::Evaluate::Check(&Report).is_ok());

	let mut Short = BBTreeMap::new();

	Short.insert(String::from("build.warm"), vec![500, 500]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Short,
			&BBTreeMap::new(),
		),
	);

	assert!(LibraryMaintain::Performance::Evaluate::Check(&Report).is_ok());

	let mut Regressed = BBTreeMap::new();

	Regressed.insert(String::from("build.warm"), vec![130, 130, 130]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
		),
	);

	let Error = LibraryMaintain::Performance::Evaluate::Check(&Report)
		.expect_err("regression fails");

	assert!(Error.contains("build.warm"));

	assert!(Error.contains("13000bp"));

	let mut Zero = BBTreeMap::new();

	Zero.insert(String::from("build.warm"), vec![0, 0, 0]);

	let Report = LibraryMaintain::Performance::Evaluate::Build_Report(
		Rows,
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Zero,
			&BBTreeMap::new(),
		),
		LibraryMaintain::Performance::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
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

	Hosted::File::WriteAtomic::Fn(&Path, &Text).expect("write scenario report");

	let Row = LibraryMaintain::Performance::Catalog::Find("ipc.round-trip")
		.expect("ipc benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect ipc samples");

	assert_eq!(Values, vec![12, 18]);

	let Startup =
		LibraryMaintain::Performance::Catalog::Find("startup.packaged")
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

	assert!(
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.is_err()
	);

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

	let Row = LibraryMaintain::Performance::Catalog::Find(
		"activation.extension-host",
	)
	.expect("activation benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect activation samples");

	assert_eq!(Values, vec![750]);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Extension_Host_Log_Burst_Extraction_Computes_Star_Activation() {
	let Root = Temporary("burst");

	let Path = Root.join("exthost.log");

	let Text = concat!(
		"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",
		"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
		"2026-12-29 21:00:00.600 [info] ExtensionService#_doActivateExtension vscode.npm, startup: true, activationEvent: '*'\n",
		"2026-12-29 21:00:00.900 [info] ExtensionService#_doActivateExtension vscode.typescript-language-features, startup: true, activationEvent: '*'\n"
	);

	Hosted::File::WriteAtomic::Fn(&Path, Text).expect("write log");

	let Row = LibraryMaintain::Performance::Catalog::Find(
		"activation.extension-host.burst",
	)
	.expect("burst benchmark");

	let Values =
		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
			.expect("collect burst samples");

	assert_eq!(Values, vec![900]);

	let Without_Burst = Root.join("without-burst.log");

	Hosted::File::WriteAtomic::Fn(
		&Without_Burst,

		concat!(
			"2026-12-29 21:00:00.000 [info] Extension host with pid 1234 started\n",

			"2026-12-29 21:00:00.250 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n"
		),
	)
	.expect("write log without burst");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Row,
			Some(&Without_Burst)
		)
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads() {
	let Root = Temporary("otlp");

	let Path = Root.join("otlp.json");

	let Base:u64 = 1_700_000_000_000_000_000;

	let Timestamp =
		|Offset_Millis:u64| (Base + Offset_Millis * 1_000_000).to_string();

	let Phase = |Offset_Millis:u64, Phase_Name:&str, Transition:&str| {
		serde_json::json!({
			"attributes":[
				{"key":Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,"value":{"stringValue":Phase_Name}},
				{"key":Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,"value":{"stringValue":Transition}},
			],
			"endTimeUnixNano":Timestamp(Offset_Millis),
			"name":Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),
			"startTimeUnixNano":Timestamp(Offset_Millis),
		})
	};

	let Span = |Name:&str, Start_Millis:u64, End_Millis:u64| {
		serde_json::json!({
			"attributes":[],
			"endTimeUnixNano":Timestamp(End_Millis),
			"name":Name,
			"startTimeUnixNano":Timestamp(Start_Millis),
		})
	};

	let Session_Start =
		Common::Generated::TelemetrySchema::SessionStartName("mountain");

	let Head = serde_json::json!({
		"resourceSpans":[{
			"resource":{"attributes":[]},
			"scopeSpans":[{
				"scope":{"name":"land.mountain"},
				"spans":[
					Phase(0, "boot", "process->boot"),
					Span(&Session_Start, 120, 120),
					Phase(300, "setup", "boot->setup"),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize.ID(), 400, 650),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan.ID(), 400, 900),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleVineStart.ID(), 950, 1000),
				],
			}],
		}],
	})
	.to_string();

	let Tail = serde_json::json!({
		"resourceSpans":[{
			"scopeSpans":[{
				"spans":[
					Span(Common::Generated::TelemetrySchema::Event::LifecycleAirStart.ID(), 1000, 1010),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart.ID(), 1020, 1200),
					Span(Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete.ID(), 300, 1250),
				],
			}],
		}],
	})
	.to_string();

	Hosted::File::WriteAtomic::Fn(&Path, &format!("{Head}\n{Tail}\n"))
		.expect("write OTLP trace");

	let Collect = |ID:&str| {
		let Row = LibraryMaintain::Performance::Catalog::Find(ID)
			.expect("benchmark row");

		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
	};

	assert_eq!(Collect("startup.phase.prelude").expect("prelude"), vec![120]);

	assert_eq!(Collect("startup.phase.setup").expect("setup"), vec![180]);

	assert_eq!(
		Collect("startup.phase.configuration-initialize")
			.expect("configuration"),
		vec![250]
	);

	assert_eq!(
		Collect("startup.phase.extensions-scan.cache-hit")
			.expect("cache hit scan"),
		vec![500]
	);

	assert_eq!(
		Collect("startup.phase.extensions-scan.live").expect("live scan"),
		vec![500]
	);

	assert_eq!(Collect("startup.phase.vine-start").expect("vine"), vec![50]);

	assert_eq!(Collect("startup.phase.air-start").expect("air"), vec![10]);

	assert_eq!(
		Collect("startup.phase.cocoon-start").expect("cocoon"),
		vec![180]
	);

	assert_eq!(
		Collect("startup.phase.post-setup").expect("post-setup"),
		vec![950]
	);

	let Cocoon_Row = LibraryMaintain::Performance::Catalog::Find(
		"startup.phase.cocoon-start",
	)
	.expect("cocoon benchmark");

	let Partial = Root.join("partial.json");

	Hosted::File::WriteAtomic::Fn(&Partial, &Head)
		.expect("write partial trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Partial)
		)
		.is_err()
	);

	let Broken = Root.join("broken.json");

	Hosted::File::WriteAtomic::Fn(&Broken, "{\"resourceSpans\":")
		.expect("write broken trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Broken)
		)
		.is_err()
	);

	let Empty = Root.join("empty.json");

	Hosted::File::WriteAtomic::Fn(&Empty, "{\"resourceSpans\":[]}")
		.expect("write empty trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Empty)
		)
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Startup_Phase_Rows_Pin_Generated_Telemetry_Names() {
	use bbtree::unsync::BBTreeMap;
	use LibraryMaintain::Performance::{
		Catalog,
		Model::{Extract, OTLP_Point},
	};

	let Span_Event = |ID:&str| {
		match Catalog::Find(ID).expect("row").Extract {
			Extract::OTLP_Span { Event } => Event,

			_ => panic!("{ID} must extract an OTLP span"),
		}
	};

	assert_eq!(
		Span_Event("startup.phase.configuration-initialize"),

		Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize
	);

	assert_eq!(
		Span_Event("startup.phase.extensions-scan.cache-hit"),
		Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan
	);

	assert_eq!(
		Span_Event("startup.phase.extensions-scan.live"),
		Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan
	);

	assert_eq!(
		Span_Event("startup.phase.vine-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleVineStart
	);

	assert_eq!(
		Span_Event("startup.phase.air-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleAirStart
	);

	assert_eq!(
		Span_Event("startup.phase.cocoon-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart
	);

	assert_eq!(
		Span_Event("startup.phase.post-setup"),
		Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete
	);

	assert_eq!(
		Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),
		"mountain:lifecycle:phase"
	);

	let Session_Start =
		Common::Generated::TelemetrySchema::SessionStartName("mountain");

	let Offset = |ID:&str| {
		match Catalog::Find(ID).expect("row").Extract {
			Extract::OTLP_Offset { From, To } => (From, To),

			_ => panic!("{ID} must extract an OTLP offset"),
		}
	};

	let Prelude = Offset("startup.phase.prelude");

	assert_eq!(Prelude.0, OTLP_Point::Lifecycle_Phase("boot"));

	assert_eq!(Prelude.1, OTLP_Point::Session_Start);

	let Setup = Offset("startup.phase.setup");

	assert_eq!(Setup.0, OTLP_Point::Session_Start);

	assert_eq!(Setup.1, OTLP_Point::Lifecycle_Phase("setup"));

	assert_eq!(OTLP_Point::Session_Start.Label(), Session_Start);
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

	Hosted::File::WriteAtomic::Fn(&Entry_Path, "{broken")
		.expect("write corrupt report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

fn Temporary(Name:&str) -> std::path::PathBuf {
	static NEXT:std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-performance",
		&format!(
			"{Name}-{}",
			NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	)
}

#[test]
fn Metrics_Report_JSONL_Store_And_Gate_Regression() {
	use LibraryMaintain::Performance::Metrics;

	let Root = Temporary("metrics");

	let Record = |Wall:u64| Hosted::Stage::Record {
		Stage:String::from("Maintain.Gate"),

		Owner:String::from("Element/Maintain/Configuration/Source/Gate.rs"),

		Timestamp_Millis:0,

		Wall_Millis:Wall,

		CPU_Millis:None,

		Peak_Memory_Bytes:None,

		Input_Digest:None,

		Output_Digest:None,

		Cache:Hosted::Stage::Cache_Status::Miss,

		Why_Rebuilt:Hosted::Stage::Why_Rebuilt::Input_Changed,

		Changed:false,

		Success:true,
	};

	let Build = |Wall:u64| {
		Metrics::Build(&Metrics::Sample {
			Stages:vec![Record(Wall)],

			..Default::default()
		})
	};

	assert!(Metrics::Budget::Validate().is_empty());

	assert!(Metrics::Budget::Rows().iter().all(|Each| {
		Each.Regression_Basis_Points > 0 && Each.Improvement_Basis_Points > 0
	}));

	let Baseline = Build(100);

	let Within = Build(110);

	let Regressed = Build(200);

	let JSONL = Metrics::Render_JSONL(&Within);

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"stage\"")));

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"why\"")));

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"fanout\"")));

	Metrics::Write_Report(&Root, &Within).expect("write metrics report");

	Metrics::Write_Baseline(&Root, &Baseline).expect("write metrics baseline");

	assert!(Metrics::Read_Report(&Root).unwrap().is_some());

	assert!(Metrics::Read_Baseline(&Root).unwrap().is_some());

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	Metrics::Write_Report(&Root, &Regressed).expect("write regressed metrics report");

	let Error = LibraryMaintain::Performance::Gate::Check(&Root)
		.expect_err("metrics regression fails gate");

	assert!(Error.contains("stage.rebuild-wall-millis"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip() {
	use LibraryMaintain::Performance::Metrics;

	let Root = Temporary("metrics-trace");

	let Trace = Root.join("trace.jsonl");

	let Records = vec![Hosted::Stage::Record {
		Stage:String::from("Maintain.Documentation.Render"),

		Owner:String::from("Element/Maintain/Configuration/Source/Documentation/Render.rs"),

		Timestamp_Millis:0,

		Wall_Millis:25,

		CPU_Millis:None,

		Peak_Memory_Bytes:None,

		Input_Digest:None,

		Output_Digest:None,

		Cache:Hosted::Stage::Cache_Status::Miss,

		Why_Rebuilt:Hosted::Stage::Why_Rebuilt::Cold,

		Changed:false,

		Success:true,
	}];

	Hosted::Stage::Write_Trace(&Trace, &Records).expect("write trace");

	let Sample = Metrics::Sample_From_Traces(&[Trace]).expect("sample from trace");

	assert_eq!(Sample.Stages.len(), 1);

	let Report = Metrics::Build(&Sample);

	assert_eq!(Report.Stages.len(), 1);

	assert_eq!(Report.Stages[0].Stage, "Maintain.Documentation.Render");

	let JSON = Metrics::Render_JSON(&Report);

	assert!(JSON.ends_with('\n'));

	assert!(JSON.contains("\"Schema\": \"land.performance.metrics/1\""));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Metrics_Process_Sample_Reads_SidePass_Shared_Summary() {
	use LibraryMaintain::Performance::Metrics;

	let Holder = Rest::CLI::Run::Inspect::Fact::SidePassCache::Shared();

	Holder.Clear();

	assert!(Metrics::Process_Sample(None, None).Side_Pass.is_none());

	let Summary = Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary {
		Hits:5,

		Misses:3,

		Derived:3,

		Published:2,

		Pruned:4,
	};

	Holder.Record(&Summary);

	let Sample = Metrics::Process_Sample(None, None);

	let Row = Sample.Side_Pass.as_ref().expect("side-pass snapshot");

	assert_eq!(Row.Hits, 5);

	assert_eq!(Row.Misses, 3);

	assert_eq!(Row.Derived, 3);

	assert_eq!(Row.Published, 2);

	assert_eq!(Row.Pruned, 4);

	let Report = Metrics::Build(&Sample);

	let Side_Pass = Report.Side_Pass.as_ref().expect("side-pass row");

	assert_eq!(Side_Pass.Hits, 5);

	assert_eq!(Side_Pass.Pruned, 4);

	let JSONL = Metrics::Render_JSONL(&Report);

	assert!(JSONL.lines().any(|Line| Line.contains("\"kind\":\"side-pass\"")));

	Holder.Clear();
}
