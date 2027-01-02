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
//!   through `Sample::Process::Fn`, projected into the report's `Side_Pass` row
//!   and emitted as a `side-pass` JSONL line.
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
	assert!(::PerformanceCore::Catalog::Validate().is_empty());

	let Rows = ::PerformanceCore::Catalog::Rows();

	for Dimension in ::PerformanceCore::Model::Dimension::All() {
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

	assert!(::PerformanceCore::Catalog::Find("size.generated").is_some());

	assert!(::PerformanceCore::Catalog::Find("size.bundle").is_some());
}

#[test]
fn Evaluate_Fails_Only_On_Meaningful_Regression() {
	use bbtree::unsync::BBTreeMap;

	let Rows = ::PerformanceCore::Catalog::Rows();

	let mut Baseline = BBTreeMap::new();

	Baseline.insert(String::from("build.warm"), vec![100, 100, 100]);

	let mut Within = BBTreeMap::new();

	Within.insert(String::from("build.warm"), vec![105, 106, 107]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Within,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());

	let mut Short = BBTreeMap::new();

	Short.insert(String::from("build.warm"), vec![500, 500]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Short,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());

	let mut Regressed = BBTreeMap::new();

	Regressed.insert(String::from("build.warm"), vec![130, 130, 130]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
		),
	);

	let Error = ::PerformanceCore::Evaluate::Check(&Report)
		.expect_err("regression fails");

	assert!(Error.contains("build.warm"));

	assert!(Error.contains("13000bp"));

	let mut Zero = BBTreeMap::new();

	Zero.insert(String::from("build.warm"), vec![0, 0, 0]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Zero,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());
}

#[test]
fn Report_Round_Trips_Through_Hosted_Stage_Budget() {
	let Report = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![10, 20, 30],

			Source: String::from("trace.jsonl"),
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
			Start_Millis: 1,
			End_Millis: 2,
			Wall_Millis: 1,
			CPU_Millis: Some(1),
			Peak_Memory_Bytes: Some(1024),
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

	let Row = ::PerformanceCore::Catalog::Find("activation.extension-host")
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

	let Row =
		::PerformanceCore::Catalog::Find("activation.extension-host.burst")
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

	let Base: u64 = 1_700_000_000_000_000_000;

	let Timestamp =
		|Offset_Millis: u64| (Base + Offset_Millis * 1_000_000).to_string();

	let Phase = |Offset_Millis: u64, Phase_Name: &str, Transition: &str| {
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

	let Span = |Name: &str, Start_Millis: u64, End_Millis: u64| {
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

	let Collect = |ID: &str| {
		let Row = ::PerformanceCore::Catalog::Find(ID).expect("benchmark row");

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

	let Cocoon_Row =
		::PerformanceCore::Catalog::Find("startup.phase.cocoon-start")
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
	use ::PerformanceCore::{
		Catalog,
		Model::{Extract, OTLP_Point},
	};

	let Span_Event = |ID: &str| {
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

	let Offset = |ID: &str| {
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
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![100, 100, 100],

			Source: String::from("baseline"),
		}],
		Vec::new(),
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Baseline_Name,
		&Baseline,
	)
	.expect("write baseline");

	let Within = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![105, 105, 105],

			Source: String::from("current"),
		}],
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Report_Name,
		&Within,
	)
	.expect("write within report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	let Regressed = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![130, 130, 130],

			Source: String::from("current"),
		}],
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Report_Name,
		&Regressed,
	)
	.expect("write regressed report");

	let Error = LibraryMaintain::Performance::Gate::Check(&Root)
		.expect_err("regression fails gate");

	assert!(Error.contains("build.warm"));

	let Manager = ::PerformanceCore::Store::Manager(&Root);

	let Key =
		::PerformanceCore::Store::Key(::PerformanceCore::Contract::Report_Name)
			.expect("report key");

	let Entry_Path = Manager.Root().join(Key.Relative_Path());

	Hosted::File::WriteAtomic::Fn(&Entry_Path, "{broken")
		.expect("write corrupt report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline() {
	use LibraryMaintain::{
		Build::Pipeline,
		Performance::{Command, Metrics},
		Validate::{Incremental, Select},
	};

	let _Serial = TestSupport::Serial::Fn();

	Incremental::Reset_Prune_State();

	let Root = Temporary("emit-release-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Root, true);

	let Has_Prune =
		|Report: &Metrics::Report::Row::Struct, Kind: &str| -> bool {
			let Jsonl = Metrics::Render::JSONL::Fn(Report);

			let Text = Command::Report_Text(Report);

			let Kind_Field = format!("\"kind\":\"{Kind}\"");

			let Text_Line = format!("  {Kind}: ");

			assert_eq!(
				Jsonl.contains(&Kind_Field),
				Text.contains(&Text_Line),
				"{Kind} JSONL/text parity"
			);

			Jsonl.contains(&Kind_Field)
		};

	let Stale = Incremental::Prune_Except(
		&Root,
		&[],
		None,
		Incremental::Maximum_Entries,
	);

	assert!(Incremental::Last_Prune().is_some());

	let mut Closure =
		LibraryMaintain::Validate::Impact::Closure::Empty(Select::Mode::Full);

	Closure.Stages.push(Pipeline::Stage::Gate.ID().to_string());

	let Shard =
		serde_json::json!({"root": "abc", "shards": [{"name": "Upstream"}]});

	let Certificate = serde_json::json!({"generators": 2});

	let Pipeline_Report = Pipeline::Report {
		Selection: Some(Pipeline::Selection::Regenerate),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	Metrics::Emit::Pipeline::Fn(&Root, &Pipeline_Report)
		.expect("emit pipeline");

	let Stored = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Stored.Verification_Prune.is_none());

	let Stored_Row = Stored.Pipeline.as_ref().expect("stored pipeline row");

	assert_eq!(Stored_Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Stored_Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	let Release = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct::default().With_Release(true)),
		None,
	)
	.expect("emit release verification");

	assert!(
		Release.Verification_Prune.is_none(),
		"release/bypass metrics must not carry a stale process-wide Last_Prune"
	);

	let Row = Release.Pipeline.as_ref().expect("pipeline row preserved");

	assert!(Row.Verification_Prune.is_none());

	assert!(Row.Impact.is_some());

	assert_eq!(Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	assert!(Release.Package_Prune.is_none());

	assert!(!Has_Prune(&Release, "verification-prune"));

	assert!(!Has_Prune(&Release, "package-prune"));

	assert!(!Has_Prune(&Release, "pipeline-verification-prune"));

	assert!(
		Incremental::Last_Prune().is_some(),
		"emitter must not clear the process-wide snapshot"
	);

	let Selected = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct::default()),
		None,
	)
	.expect("emit selected verification");

	assert_eq!(
		Selected.Verification_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Stale.Scanned)
	);

	assert!(
		Selected
			.Pipeline
			.as_ref()
			.expect("selected pipeline row")
			.Verification_Prune
			.is_none()
	);

	assert!(Has_Prune(&Selected, "verification-prune"));

	assert!(!Has_Prune(&Selected, "package-prune"));

	assert!(!Has_Prune(&Selected, "pipeline-verification-prune"));

	let Full_Plan = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct {
			Full: true,
			..Default::default()
		}),
		None,
	)
	.expect("emit full-plan verification");

	assert!(Full_Plan.Verification_Prune.is_none());

	assert!(Full_Plan.Package_Prune.is_none());

	assert!(Full_Plan.Pipeline.is_some());

	assert!(!Has_Prune(&Full_Plan, "verification-prune"));

	assert!(!Has_Prune(&Full_Plan, "package-prune"));

	assert!(!Has_Prune(&Full_Plan, "pipeline-verification-prune"));

	let Explicit =
		Metrics::Emit::Verification::With_Bypass(&Root, None, None, None, true)
			.expect("emit explicit bypass verification");

	assert!(Explicit.Verification_Prune.is_none());

	assert!(Explicit.Package_Prune.is_none());

	assert!(Explicit.Pipeline.is_some());

	assert!(!Has_Prune(&Explicit, "verification-prune"));

	assert!(!Has_Prune(&Explicit, "package-prune"));

	assert!(!Has_Prune(&Explicit, "pipeline-verification-prune"));

	let Process = Metrics::Emit::Process::With_Bypass(&Root, None, None, true)
		.expect("emit explicit bypass process");

	assert!(Process.Verification_Prune.is_none());

	assert!(Process.Package_Prune.is_none());

	assert!(Process.Pipeline.is_some());

	assert!(!Has_Prune(&Process, "verification-prune"));

	assert!(!Has_Prune(&Process, "package-prune"));

	assert!(!Has_Prune(&Process, "pipeline-verification-prune"));

	let Process_Normal =
		Metrics::Emit::Process::Fn(&Root, None, None).expect("emit process");

	assert_eq!(
		Process_Normal.Verification_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Stale.Scanned)
	);

	assert!(Has_Prune(&Process_Normal, "verification-prune"));

	assert!(!Has_Prune(&Process_Normal, "package-prune"));

	assert!(!Has_Prune(&Process_Normal, "pipeline-verification-prune"));

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Package_Stale = LibraryMaintain::Build::Package::Cache::Prune(
		&Root,
		None,
		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	assert_eq!(
		LibraryMaintain::Build::Package::Cache::Last_Prune()
			.as_ref()
			.map(|Each| Each.Scanned),
		Some(Package_Stale.Scanned)
	);

	let Bypass_Pipeline = Pipeline::Report {
		Selection: Some(Pipeline::Selection::Regenerate),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	Metrics::Emit::Pipeline::Fn(&Root, &Bypass_Pipeline)
		.expect("emit bypass pipeline");

	let Bypass_Metrics = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Bypass_Metrics.Verification_Prune.is_none());

	assert!(Bypass_Metrics.Package_Prune.is_none());

	let Bypass_Row =
		Bypass_Metrics.Pipeline.as_ref().expect("bypass pipeline row");

	assert!(Bypass_Row.Shard_Provenance.is_none());

	assert!(Bypass_Row.Certificate_Outcomes.is_none());

	assert!(!Has_Prune(&Bypass_Metrics, "verification-prune"));

	assert!(!Has_Prune(&Bypass_Metrics, "package-prune"));

	assert!(!Has_Prune(&Bypass_Metrics, "pipeline-verification-prune"));

	let Deferred_Pipeline =
		Pipeline::Report { Bypass: false, ..Bypass_Pipeline };

	Metrics::Emit::Pipeline::Fn(&Root, &Deferred_Pipeline)
		.expect("emit deferred pipeline");

	let Deferred_Metrics = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Deferred_Metrics.Verification_Prune.is_none());

	assert_eq!(
		Deferred_Metrics.Package_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Package_Stale.Scanned)
	);

	let Deferred_Row =
		Deferred_Metrics.Pipeline.as_ref().expect("deferred pipeline row");

	assert!(Deferred_Row.Shard_Provenance.is_none());

	assert!(Deferred_Row.Certificate_Outcomes.is_none());

	assert!(!Has_Prune(&Deferred_Metrics, "verification-prune"));

	assert!(Has_Prune(&Deferred_Metrics, "package-prune"));

	assert!(!Has_Prune(&Deferred_Metrics, "pipeline-verification-prune"));

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Root);
}

fn Temporary(Name: &str) -> std::path::PathBuf {
	static NEXT: std::sync::atomic::AtomicUsize =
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

fn Budget_Row<'a>(
	Rows: &'a [serde_json::Value],

	ID: &str,
) -> &'a serde_json::Value {
	Rows.iter()
		.find(|Each| Each["id"] == ID)
		.unwrap_or_else(|| panic!("budget row {ID} missing"))
}

#[test]
fn Metrics_Budget_Verdict_JSON_JSONL_Export_Covers_Closure_Prune_And_Trace_Only()
 {
	use LibraryMaintain::Performance::Metrics;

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

	let Baseline = Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
		Stages: vec![Record(100)],

		Selection: Some(Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(2),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			LibraryMaintain::Validate::Incremental::Prune_Report {
				Scanned: 10,

				Kept: 6,

				Pruned: 2,

				Corrupt: 1,

				Failed: 0,

				Reclaimed_Bytes: 100,

				Invalidated: 1,

				..Default::default()
			},
		),

		..Default::default()
	});

	let Measured = Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
		Stages: vec![Record(200)],

		Selection: Some(Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(4),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			LibraryMaintain::Validate::Incremental::Prune_Report {
				Scanned: 10,

				Kept: 5,

				Pruned: 4,

				Corrupt: 1,

				Failed: 0,

				Reclaimed_Bytes: 50,

				Invalidated: 2,

				..Default::default()
			},
		),

		..Default::default()
	});

	let Json = Metrics::Budget::Evaluate_JSON::Fn(&Measured, &Baseline);

	assert_eq!(Json, Metrics::Budget::Evaluate_JSON::Fn(&Measured, &Baseline));

	assert_eq!(Json["schema"], "Land.PerformanceBudgetVerdicts/1");

	let Rows = Json["rows"].as_array().expect("verdict rows");

	assert_eq!(Rows.len(), Metrics::Budget::Rows::Fn().len());

	let Evaluated = Metrics::Budget::Evaluate::Fn(&Measured, &Baseline);

	assert_eq!(Evaluated.len(), Rows.len());

	for (Index, Result_Row) in Evaluated.iter().enumerate() {
		assert_eq!(Rows[Index]["id"], Result_Row.ID.as_str());

		assert_eq!(Rows[Index]["unit"], Result_Row.Unit.as_str());

		assert_eq!(
			Rows[Index]["baseline"],
			Result_Row
				.Baseline
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(
			Rows[Index]["measured"],
			Result_Row
				.Measured
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		match &Result_Row.Evaluation {
			Some(Evaluation) => {
				assert_eq!(
					Rows[Index]["evaluation"]["verdict"],
					Evaluation.Verdict.As_Str()
				);

				assert_eq!(
					Rows[Index]["evaluation"]["baseline"],
					Evaluation.Baseline
				);

				assert_eq!(
					Rows[Index]["evaluation"]["measured"],
					Evaluation.Measured
				);

				assert_eq!(
					Rows[Index]["evaluation"]["tolerance_basis_points"],
					Evaluation.Tolerance_Basis_Points as u64
				);

				assert_eq!(
					Rows[Index]["evaluation"]["ratio_basis_points"],
					Evaluation
						.Ratio_Basis_Points
						.map(|Each| serde_json::Value::from(Each))
						.unwrap_or(serde_json::Value::Null)
				);

				assert_eq!(
					Rows[Index]["evaluation"]["delta_basis_points"],
					Evaluation
						.Delta_Basis_Points
						.map(|Each| serde_json::Value::from(Each))
						.unwrap_or(serde_json::Value::Null)
				);

				assert_eq!(
					Rows[Index]["evaluation"]["baseline_samples"],
					Evaluation.Baseline_Samples as u64
				);

				assert_eq!(
					Rows[Index]["evaluation"]["measured_samples"],
					Evaluation.Measured_Samples as u64
				);
			},

			None => assert!(Rows[Index]["evaluation"].is_null()),
		}
	}

	assert_eq!(
		Budget_Row(Rows, "selection.impact-producers")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-pruned")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-corrupt")["evaluation"]["verdict"],
		"within"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-reclaimed-bytes")["evaluation"]["verdict"],
		"improved"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.invalidated")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "stage.rebuild-wall-millis")["evaluation"]["verdict"],
		"regressed"
	);

	assert!(Budget_Row(Rows, "fact.index-misses")["evaluation"].is_null());

	assert_eq!(
		Json["summary"]["rows"],
		Metrics::Budget::Rows::Fn().len() as u64
	);

	assert_eq!(Json["summary"]["regressed"], 4);

	assert_eq!(Json["summary"]["improved"], 1);

	assert_eq!(
		Json["summary"]["comparable"].as_u64().unwrap_or(0)
			+ Json["summary"]["incomparable"].as_u64().unwrap_or(0),
		Metrics::Budget::Rows::Fn().len() as u64
	);

	let Lines = Metrics::Budget::Evaluate_JSONL::Fn(&Measured, &Baseline);

	assert_eq!(
		Lines,
		Metrics::Budget::Evaluate_JSONL::Fn(&Measured, &Baseline)
	);

	let Parsed: Vec<serde_json::Value> = Lines
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
		.collect();

	assert_eq!(Parsed.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Parsed.iter().all(|Each| Each["kind"] == "budget"));

	for (Index, Result_Row) in Evaluated.iter().enumerate() {
		assert_eq!(Parsed[Index]["id"], Result_Row.ID.as_str());

		assert_eq!(Parsed[Index]["unit"], Result_Row.Unit.as_str());

		assert_eq!(
			Parsed[Index]["baseline"],
			Result_Row
				.Baseline
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(
			Parsed[Index]["measured"],
			Result_Row
				.Measured
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(Parsed[Index]["evaluation"], Rows[Index]["evaluation"]);
	}

	assert_eq!(Parsed[0]["id"], Metrics::Budget::Rows::Fn()[0].ID);

	assert!(Metrics::Budget::Check::Fn(&Measured, &Baseline).is_err());

	let Report_JSONL = Metrics::Render::JSONL::Fn(&Measured);

	assert!(
		!Report_JSONL.lines().any(|Each| Each.contains("\"kind\":\"budget\""))
	);

	let Trace = Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	let Trace_Json = Metrics::Budget::Evaluate_JSON::Fn(&Trace, &Trace);

	assert_eq!(Trace_Json, Metrics::Budget::Evaluate_JSON::Fn(&Trace, &Trace));

	let Trace_Rows = Trace_Json["rows"].as_array().expect("trace rows");

	assert_eq!(Trace_Rows.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Trace_Rows.iter().all(|Each| {
		Each["baseline"].is_null()
			&& Each["measured"].is_null()
			&& Each["evaluation"].is_null()
	}));

	assert_eq!(Trace_Json["summary"]["evaluated"], 0);

	assert_eq!(Trace_Json["summary"]["comparable"], 0);

	assert_eq!(Trace_Json["summary"]["regressed"], 0);

	assert_eq!(
		Trace_Json["summary"]["incomparable"],
		Metrics::Budget::Rows::Fn().len() as u64
	);

	let Trace_Lines = Metrics::Budget::Evaluate_JSONL::Fn(&Trace, &Trace);

	assert_eq!(
		Trace_Lines,
		Metrics::Budget::Evaluate_JSONL::Fn(&Trace, &Trace)
	);

	let Trace_Parsed: Vec<serde_json::Value> = Trace_Lines
		.lines()
		.map(|Each| {
			serde_json::from_str(Each).expect("trace budget jsonl line")
		})
		.collect();

	assert_eq!(Trace_Parsed.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Trace_Parsed.iter().all(|Each| {
		Each["kind"] == "budget" && Each["evaluation"].is_null()
	}));

	assert!(Metrics::Budget::Check::Fn(&Trace, &Trace).is_ok());
}

#[test]
fn Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce() {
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

	Closure.Stages.push(String::from("gate"));

	let Report = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: Some(Closure),

		Shard_Provenance: Some(
			serde_json::json!({"error": "unreadable", "shards": []}),
		),

		Certificate_Outcomes: Some(
			serde_json::json!({"collector": null, "outcomes": []}),
		),
	};

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("pipeline jsonl line"))
		.collect();

	let Kinds: Vec<&str> = Lines
		.iter()
		.map(|Each| Each["kind"].as_str().expect("jsonl kind"))
		.collect();

	assert_eq!(
		Kinds,
		vec!["savings", "shard-provenance", "certificate-outcomes"]
	);

	for Kind in ["shard-provenance", "certificate-outcomes"] {
		assert_eq!(
			Lines.iter().filter(|Each| Each["kind"] == Kind).count(),
			1,
			"{Kind}"
		);
	}

	assert_eq!(Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Lines[0]["verification_prune"]["pruned"], 2);

	assert_eq!(Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Lines[2]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	let Without = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Without_Lines: Vec<serde_json::Value> = Without
		.To_JSONL()
		.lines()
		.map(|Each| {
			serde_json::from_str(Each).expect("bypass pipeline jsonl line")
		})
		.collect();

	assert_eq!(Without_Lines.len(), 1);

	assert_eq!(Without_Lines[0]["kind"], "savings");

	assert!(Without_Lines[0]["impact"].is_null());

	assert!(Without_Lines[0]["verification_prune"].is_null());

	assert!(Without_Lines[0]["shard_provenance"].is_null());

	assert!(Without_Lines[0]["certificate_outcomes"].is_null());
}

#[test]
fn Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively() {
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

	Closure.Fact_Families.push(String::from("Service"));

	Closure.Producers.push(String::from("Maintain.Codegen"));

	Closure.Artifacts.push(String::from("Generated/Table.ts"));

	Closure.Stages.push(String::from("gate"));

	Closure.Shards.push(String::from("Contract"));

	Closure.Reasons.push(String::from("changed"));

	let Report = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: Some(Closure),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Row = Metrics::Pipeline::Row::Struct::From_Report(&Report);

	let Lines = Command::Pipeline_Row_Text(&Row);

	assert_eq!(Lines, Command::Pipeline_Row_Text(&Row));

	assert_eq!(Lines.len(), 2);

	assert_eq!(
		Lines[0],
		"  pipeline-impact: mode=full full_fallback=false owners=1 fact_families=1 producers=1 artifacts=1 stages=1 shards=1 cross_owner=0 cross_shard=0 reasons=1 total=6"
	);

	assert_eq!(
		Lines[1],
		"  pipeline-verification-prune: scanned=5 kept=3 pruned=2 corrupt=1 failed=0 reclaimed_bytes=1024 invalidated=1 namespaces=0"
	);

	assert!(
		Command::Pipeline_Row_Text(&Metrics::Pipeline::Row::Struct::default())
			.is_empty()
	);

	let Only_Impact = LibraryMaintain::Build::Pipeline::Report {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Report.Impact.clone(),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Impact_Lines = Command::Pipeline_Row_Text(
		&Metrics::Pipeline::Row::Struct::From_Report(&Only_Impact),
	);

	assert_eq!(Impact_Lines.len(), 1);

	assert!(Impact_Lines[0].starts_with("  pipeline-impact: mode=full"));

	let Only_Prune = LibraryMaintain::Build::Pipeline::Report {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Report.Verification_Prune.clone(),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Prune_Lines = Command::Pipeline_Row_Text(
		&Metrics::Pipeline::Row::Struct::From_Report(&Only_Prune),
	);

	assert_eq!(Prune_Lines.len(), 1);

	assert!(
		Prune_Lines[0].starts_with("  pipeline-verification-prune: scanned=5")
	);
}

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

#[test]
fn Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("emit-bypass-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Root, true);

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

	let Bypass = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: Some(Prune.clone()),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Emitted = Metrics::Emit::Pipeline::Fn(&Root, &Bypass)
		.expect("emit bypass pipeline");

	assert!(Emitted.Verification_Prune.is_none());

	let Row = Emitted.Pipeline.as_ref().expect("bypass pipeline row");

	assert!(Row.Bypass);

	assert!(Row.Verification_Prune.is_none());

	assert_eq!(
		Metrics::Budget::Value::Fn(&Emitted, "verification.prune-pruned"),
		None
	);

	assert_eq!(
		Metrics::Budget::Value::Fn(&Emitted, "verification.invalidated"),
		None
	);

	let Stored = Metrics::Store::Report::Read(&Root)
		.expect("read metrics")
		.expect("stored metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(
		Stored
			.Pipeline
			.as_ref()
			.expect("stored pipeline row")
			.Verification_Prune
			.is_none()
	);

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Emitted))
			.expect("bypass json");

	assert!(Json["Verification_Prune"].is_null());

	assert!(Json["Pipeline"]["Verification_Prune"].is_null());

	let Jsonl = Metrics::Render::JSONL::Fn(&Emitted);

	assert!(!Jsonl.contains("\"kind\":\"verification-prune\""));

	assert!(!Jsonl.contains("\"kind\":\"pipeline-verification-prune\""));

	let Text = Command::Report_Text(&Emitted);

	assert!(!Text.contains("  verification-prune: "));

	assert!(!Text.contains("  pipeline-verification-prune: "));

	let Normal = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Normal_Emitted = Metrics::Emit::Pipeline::Fn(&Root, &Normal)
		.expect("emit normal pipeline");

	assert_eq!(
		Normal_Emitted.Verification_Prune.as_ref().map(|Each| Each.Pruned),
		Some(2)
	);

	assert_eq!(
		Normal_Emitted
			.Pipeline
			.as_ref()
			.expect("normal pipeline row")
			.Verification_Prune
			.as_ref()
			.map(|Each| Each.Pruned),
		Some(2)
	);

	let Normal_Jsonl = Metrics::Render::JSONL::Fn(&Normal_Emitted);

	assert!(Normal_Jsonl.contains("\"kind\":\"verification-prune\""));

	assert!(Normal_Jsonl.contains("\"kind\":\"pipeline-verification-prune\""));

	let Normal_Text = Command::Report_Text(&Normal_Emitted);

	assert!(Normal_Text.contains("  verification-prune: "));

	assert!(Normal_Text.contains("  pipeline-verification-prune: "));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests()
 {
	use LibraryMaintain::Performance::{Command, Metrics};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	Closure.Stages.push(String::from("gate"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(serde_json::json!({
			"certificate_cache":null,
			"certificate_outcomes":[],
			"root_all":"root-all",
			"shard_outcomes":[{
				"cache":"hit",
				"name":"Contract",
				"namespace":"maintain-provenance-shard",
				"passed":true,
				"stage":"Maintain.Provenance.Shard",
				"why":"current",
			}],
			"shards":[{"root":"root-contract","shard":"Contract"}],
		})),

		Certificate_Outcomes: Some(serde_json::json!({
			"collector":null,
			"outcomes":[],
		})),
	};

	let Row = Metrics::Pipeline::Row::Struct::From_Report(&Pipeline);

	let Detail = Command::Pipeline_Row_Detail_Text(&Row);

	assert!(Detail.iter().any(|Each| {
		Each == "    pipeline-shard-outcome stage=Maintain.Provenance.Shard name=Contract namespace=maintain-provenance-shard cache=hit why=current passed=true"
	}));

	assert!(
		!Detail
			.iter()
			.any(|Each| Each.contains("pipeline-shard-outcome-detail"))
	);

	assert_eq!(
		Detail
			.iter()
			.filter(|Each| Each.contains("pipeline-certificate-outcome "))
			.count(),
		0
	);

	let Context = Command::Pipeline_Row_Text(&Row);

	assert_eq!(Context.len(), 3);

	assert!(Context[0].starts_with("  pipeline-impact: "));

	assert!(Context[1].starts_with("  pipeline-shard-provenance: "));

	assert!(Context[2].starts_with("  pipeline-certificate-outcomes: "));

	let Jsonl = Metrics::Render::JSONL::Fn(&Metrics::Build::Fn(
		&Metrics::Sample::Input::Struct {
			Pipeline: Some(Row),

			..Default::default()
		},
	));

	assert!(Jsonl.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-outcome\"")
			&& !Each.contains("input_digest")
	}));

	assert!(!Jsonl.contains("\"kind\":\"pipeline-shard-outcome-detail\""));
}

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
