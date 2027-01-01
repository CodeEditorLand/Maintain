//! # PerformanceCore::Catalog: the one portable benchmark and relative-budget table
//!
//! ## Contract
//!
//! - `Rows()`: the closed benchmark table covering every `Dimension` with
//!   relative basis-point tolerances and minimum sample counts. Startup rows
//!   separate the measurable phases from the existing hooks: prelude
//!   (`mountain:lifecycle:phase` boot event to `land:mountain:session:start`),
//!   setup entry (to the `setup` phase event), config pass 1
//!   (`lifecycle:config:initialize`), extension scan cache-hit versus live
//!   (`lifecycle:extensions:scan`), Vine/Air/Cocoon start
//!   (`lifecycle:vine:start`, `lifecycle:air:start`, `lifecycle:cocoon:start`),
//!   whole post-setup (`lifecycle:postsetup:complete`), total startup-ready
//!   from the Mountain log, packaged startup from the scenario report and the
//!   Sky bridge install scenario step. Extension activation rows separate the
//!   overall maximum from the `*` startup activation burst. The post-scan
//!   configuration re-merge phase was removed (task-144): the single merge is
//!   `lifecycle:config:initialize` and no re-merge row exists.
//! - `Find(ID)`: looks one benchmark up by stable ID.
//! - `Validate()`: structural findings for empty/duplicate IDs, empty
//!   descriptions, unknown units, non-relative (zero) tolerances, missing
//!   dimensions, invalid sample floors and mismatched source/extractor pairs.
//! - `Plan_JSON()`: deterministic machine-readable catalog projection for
//!   `Maintain Performance --Plan --JSON`.
//! - `MUST` keep generated/bundle size rows pointing at the size owner's typed
//!   `Ownership::Size::Model::Report` entries instead of maintaining a second
//!   size inventory.
//!
//! ## Limits
//!
//! - Rows define measurement sources and relative budgets only; they never run
//!   builds, launch apps or write traces.

/// Every benchmark row in catalog order.
pub fn Rows() -> &'static [Benchmark] {

	static ROWS:&[Benchmark] = &[
		Benchmark {
			ID:"build.cold",

			Dimension:Dimension::Cold_Build,

			Title:"Cold build wall time",

			Description:"Sum of recorded stage wall times from a cold Maintain build stage trace (`Hosted::Stage` default sink).",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},

		Benchmark {
			ID:"build.warm",

			Dimension:Dimension::Warm_Build,

			Title:"Warm build wall time",

			Description:"Sum of recorded stage wall times from a warm Maintain build stage trace.",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},

		Benchmark {
			ID:"build.incremental-change-to-package",

			Dimension:Dimension::Incremental_Change_To_Package,

			Title:"Incremental change-to-package wall time",

			Description:"Sum of recorded stage wall times from an incremental change-to-package Maintain build stage trace.",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},

		Benchmark {
			ID:"startup.packaged",

			Dimension:Dimension::Startup,

			Title:"Packaged startup latency",

			Description:"Duration of the `startup` packaged-launch step in a `land.scenario-runner.report/1` report.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Scenario_Report,

			Extract:Extract::Scenario_Step { Prefix:"startup" },
		},

		Benchmark {
			ID:"startup.mountain-log",

			Dimension:Dimension::Startup,

			Title:"Mountain startup-ready latency",

			Description:"Startup-ready milliseconds parsed from existing Mountain `[Boot] [Perf] Startup ready in <N>ms` log lines.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Mountain_Log,

			Extract:Extract::Mountain_Startup,
		},

		Benchmark {
			ID:"startup.phase.prelude",

			Dimension:Dimension::Startup,

			Title:"Boot prelude to session start",

			Description:"Milliseconds from the `mountain:lifecycle:phase` boot event to the `land:mountain:session:start` event in an OTLP trace payload: single-instance claim, Parse::Run prelude, runtime build, CLI/route resolution and telemetry initialization.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Offset { From:OTLP_Point::Lifecycle_Phase("boot"), To:OTLP_Point::Session_Start },
		},

		Benchmark {
			ID:"startup.phase.setup",

			Dimension:Dimension::Startup,

			Title:"Session start to setup hook entry",

			Description:"Milliseconds from `land:mountain:session:start` to the `mountain:lifecycle:phase` `setup` event in an OTLP trace payload: State::Prepare, Window::Build and the setup-hook entry.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Offset { From:OTLP_Point::Session_Start, To:OTLP_Point::Lifecycle_Phase("setup") },
		},

		Benchmark {
			ID:"startup.phase.configuration-initialize",

			Dimension:Dimension::Startup,

			Title:"Configuration pass 1",

			Description:"Duration of the `lifecycle:config:initialize` OTLP span: the single startup configuration merge over the generated default layer plus user, workspace, folder and memory layers.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize },
		},

		Benchmark {
			ID:"startup.phase.extensions-scan.cache-hit",

			Dimension:Dimension::Startup,

			Title:"Extension scan (pre-baked cache hit)",

			Description:"Duration of the `lifecycle:extensions:scan` OTLP span from a packaged run whose Mountain.dev.log carries the `[ExtensionScanner] Cache hit:` marker (default launch using the bundled extension manifest cache).",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan },
		},

		Benchmark {
			ID:"startup.phase.extensions-scan.live",

			Dimension:Dimension::Startup,

			Title:"Extension scan (live disk scan)",

			Description:"Duration of the `lifecycle:extensions:scan` OTLP span from a packaged run whose Mountain.dev.log carries the `[ExtensionScanner] Cache miss` or `[ExtensionScanner] Scanning <N> paths in parallel` marker (custom extension scan path or Test switch).",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan },
		},

		Benchmark {
			ID:"startup.phase.vine-start",

			Dimension:Dimension::Startup,

			Title:"Vine gRPC server start",

			Description:"Duration of the `lifecycle:vine:start` OTLP span: Vine gRPC listener bind during post-setup.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleVineStart },
		},

		Benchmark {
			ID:"startup.phase.air-start",

			Dimension:Dimension::Startup,

			Title:"Air sidecar start",

			Description:"Duration of the `lifecycle:air:start` OTLP span: detached Air sidecar hand-off after Vine is listening.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleAirStart },
		},

		Benchmark {
			ID:"startup.phase.cocoon-start",

			Dimension:Dimension::Startup,

			Title:"Cocoon sidecar start",

			Description:"Duration of the Cocoon start lifecycle OTLP span (`LifecycleCocoonStart`): Cocoon sidecar spawn and handshake after the extension scan and configuration merge complete.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart },
		},

		Benchmark {
			ID:"startup.phase.post-setup",

			Dimension:Dimension::Startup,

			Title:"Whole post-setup sequence",

			Description:"Duration of the `lifecycle:postsetup:complete` OTLP span: configuration merge and extension scan in parallel, Vine/Air/Cocoon start and the ready phase broadcast.",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::OTLP_Trace,

			Extract:Extract::OTLP_Span { Event:Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete },
		},

		Benchmark {
			ID:"startup.sky-bridge-install",

			Dimension:Dimension::Startup,

			Title:"Sky bridge install",

			Description:"Duration of the `sky-bridge-install` observe step in a `land.scenario-runner.report/1` report: time from the launched app's control planes becoming ready until the `sky-bridge` observer reports `window.__CEL_SKY_BRIDGE_CLEANUP__` installed.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Scenario_Report,

			Extract:Extract::Scenario_Step { Prefix:"sky-bridge-install" },
		},

		Benchmark {
			ID:"activation.extension-host",

			Dimension:Dimension::Extension_Activation,

			Title:"Extension activation latency",

			Description:"Maximum activation latency from host start to the last activation event in the extension-host log segment (`Scenario::Log::Segment`).",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Extension_Host_Log,

			Extract:Extract::Extension_Activation,
		},

		Benchmark {
			ID:"activation.extension-host.burst",

			Dimension:Dimension::Extension_Activation,

			Title:"Extension activation `*` burst",

			Description:"Maximum latency from the extension-host start line to the last activation whose activation event is `*` in the extension-host log segment (`Scenario::Log::Segment`).",

			Unit:"milliseconds",

			Regression_Basis_Points:3_000,

			Improvement_Basis_Points:3_000,

			Minimum_Samples:3,

			Source:Source::Extension_Host_Log,

			Extract:Extract::Extension_Activation_Event { Event:"*" },
		},

		Benchmark {
			ID:"ipc.round-trip",

			Dimension:Dimension::IPC_Round_Trip,

			Title:"IPC round-trip latency",

			Description:"Durations of `ipc-round-trip`/`ipc-round-trip-*` request steps in a `land.scenario-runner.report/1` report.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Scenario_Report,

			Extract:Extract::Scenario_Step { Prefix:"ipc-round-trip" },
		},

		Benchmark {
			ID:"memory.build-peak",

			Dimension:Dimension::Peak_Memory,

			Title:"Build peak memory",

			Description:"Maximum recorded `Peak_Memory_Bytes` from a Maintain build stage trace (`Hosted::Stage` own-process high-water mark).",

			Unit:"bytes",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Peak_Memory,
		},

		Benchmark {
			ID:"size.generated",

			Dimension:Dimension::Generated_Size,

			Title:"Generated artifact size",

			Description:"Generated artifact bytes summed from the size owner's typed `Ownership::Size::Model::Report` entries (`generated-rust`, `generated-typescript`, `manifest`).",

			Unit:"bytes",

			Regression_Basis_Points:500,

			Improvement_Basis_Points:500,

			Minimum_Samples:1,

			Source:Source::Size_Report,

			Extract:Extract::Size_Categories { Categories:&["generated-rust", "generated-typescript", "manifest"] },
		},

		Benchmark {
			ID:"size.bundle",

			Dimension:Dimension::Bundle_Size,

			Title:"Bundle size",

			Description:"Bundle bytes summed from the size owner's typed `Ownership::Size::Model::Report` entries (`bundle`, `package`).",

			Unit:"bytes",

			Regression_Basis_Points:1_000,

			Improvement_Basis_Points:1_000,

			Minimum_Samples:1,

			Source:Source::Size_Report,

			Extract:Extract::Size_Categories { Categories:&["bundle", "package"] },
		},
	];

	ROWS
}

/// Look one benchmark up by stable ID.
pub fn Find(ID: &str) -> Option<&'static Benchmark> {

	Rows().iter().find(|Each| Each.ID == ID)
}

/// Structural catalog findings; empty means the table is valid.
pub fn Validate() -> Vec<String> {

	let mut Findings: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Row in Rows() {
		if Row.ID.is_empty() || !Seen.insert(Row.ID) {
			Findings.push(format!(
				"benchmark id `{}` is empty or repeated",

				Row.ID
			));
		}

		if Row.Title.is_empty() || Row.Description.is_empty() {
			Findings.push(format!(
				"benchmark `{}` has an empty title or description",

				Row.ID
			));
		}

		if Row.Unit != "milliseconds" && Row.Unit != "bytes" {
			Findings.push(format!(
				"benchmark `{}` has unknown unit `{}`",

				Row.ID, Row.Unit
			));
		}

		if Row.Regression_Basis_Points == 0 || Row.Improvement_Basis_Points == 0
		{
			Findings.push(format!(
				"benchmark `{}` must use positive relative basis-point tolerances",

				Row.ID
			));
		}

		if Row.Minimum_Samples == 0 {
			Findings.push(format!(
				"benchmark `{}` must require at least one sample",

				Row.ID
			));
		}

		let Compatible = match (Row.Source, Row.Extract) {
			(
				Source::Stage_Trace,

				Extract::Stage_Total_Wall | Extract::Stage_Peak_Memory,
			) => true,

			(Source::Scenario_Report, Extract::Scenario_Step { .. }) => true,

			(
				Source::Extension_Host_Log,

				Extract::Extension_Activation
				| Extract::Extension_Activation_Event { .. },
			) => true,

			(Source::Mountain_Log, Extract::Mountain_Startup) => true,

			(Source::Size_Report, Extract::Size_Categories { .. }) => true,

			(
				Source::OTLP_Trace,

				Extract::OTLP_Span { .. } | Extract::OTLP_Offset { .. },
			) => true,

			_ => false,
		};

		if !Compatible {
			Findings.push(format!(
				"benchmark `{}` source `{}` does not match extractor `{}`",

				Row.ID,

				Row.Source.As_Str(),

				Row.Extract.Label()
			));
		}
	}

	for Each_Dimension in Dimension::All() {
		if !Rows().iter().any(|Each| Each.Dimension == Each_Dimension) {
			Findings.push(format!(
				"dimension `{}` has no benchmark row",

				Each_Dimension.As_Str()
			));
		}
	}

	Findings
}

/// Machine-readable catalog projection for `Maintain Performance --Plan
/// --JSON`.
pub fn Plan_JSON() -> serde_json::Value {

	serde_json::json!({
		"Rows":Rows().iter().map(|Each| serde_json::json!({
			"Description":Each.Description,
			"Dimension":Each.Dimension.As_Str(),
			"Extract":Each.Extract.Label(),
			"ID":Each.ID,
			"Improvement_Basis_Points":Each.Improvement_Basis_Points,
			"Minimum_Samples":Each.Minimum_Samples,
			"Regression_Basis_Points":Each.Regression_Basis_Points,
			"Source":Each.Source.As_Str(),
			"Title":Each.Title,
			"Unit":Each.Unit,
		})).collect::<Vec<_>>(),
		"Schema":"land.performance.catalog/1",
	})
}

use bbtree::unsync::BBTreeSet;

use super::Model::{Benchmark, Dimension, Extract, OTLP_Point, Source};
