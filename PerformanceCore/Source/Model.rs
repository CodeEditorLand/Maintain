//! # PerformanceCore::Model: typed dimensions, trace sources and benchmark rows
//!
//! ## Contract
//!
//! - `Dimension`: the closed performance vocabulary: cold build, warm build,
//!   incremental change-to-package, startup, extension activation, IPC
//!   round-trip, peak memory, generated size and bundle size.
//! - `Source`: the existing trace owner a benchmark row reads: `Hosted::Stage`
//!   trace JSONL, scenario report, extension-host log, Mountain startup log or
//!   the size owner's typed report, plus the OTLP JSON trace payloads the
//!   existing Mountain/Cocoon `otel_span!`/`otel_event!` hooks post to the
//!   collector (`/v1/traces`).
//! - `Extract`: the typed value a row extracts from its source; no free-form
//!   selectors or hidden parsing modes.
//! - `OTLP_Point`: one addressable timestamp inside an OTLP trace payload:
//!   either a span/event wire name or one `mountain:lifecycle:phase` event
//!   selected by its generated `lifecycle.phase` attribute value.
//! - `Benchmark`: one portable benchmark definition with stable ID, dimension,
//!   unit, relative regression/improvement tolerances in basis points, minimum
//!   samples, source and extractor.
//! - `MUST` keep every threshold relative (basis points); no absolute time,
//!   byte or count ceiling lives in a row.
//!
//! ## Limits
//!
//! - Holds data shapes only; `Catalog` owns rows, `Trace` owns extraction and
//!   `Evaluate` owns comparisons.

/// One performance dimension.
#[derive(
	Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum Dimension {
	/// Complete cold build wall time.
	Cold_Build,

	/// Warm build wall time with current caches.
	Warm_Build,

	/// Incremental change-to-package wall time.
	Incremental_Change_To_Package,

	/// Packaged application startup latency.
	Startup,

	/// Extension-host extension activation latency.
	Extension_Activation,

	/// IPC round-trip latency.
	IPC_Round_Trip,

	/// Peak memory footprint.
	Peak_Memory,

	/// Generated artifact size.
	Generated_Size,

	/// Bundle size.
	Bundle_Size,
}

impl Dimension {
	/// Canonical kebab-case label used in reports and text output.
	pub fn As_Str(self) -> &'static str {
		match self {
			Dimension::Cold_Build => "cold-build",

			Dimension::Warm_Build => "warm-build",

			Dimension::Incremental_Change_To_Package => {
				"incremental-change-to-package"
			},

			Dimension::Startup => "startup",

			Dimension::Extension_Activation => "extension-activation",

			Dimension::IPC_Round_Trip => "ipc-round-trip",

			Dimension::Peak_Memory => "peak-memory",

			Dimension::Generated_Size => "generated-size",

			Dimension::Bundle_Size => "bundle-size",
		}
	}

	/// Every dimension in catalog coverage order.
	pub fn All() -> [Dimension; 9] {
		[
			Dimension::Cold_Build,
			Dimension::Warm_Build,
			Dimension::Incremental_Change_To_Package,
			Dimension::Startup,
			Dimension::Extension_Activation,
			Dimension::IPC_Round_Trip,
			Dimension::Peak_Memory,
			Dimension::Generated_Size,
			Dimension::Bundle_Size,
		]
	}
}

/// Existing trace owner a benchmark row reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {

	/// `Hosted::Stage` structured trace JSONL.
	Stage_Trace,

	/// `Scenario::Report` structured scenario report.
	Scenario_Report,

	/// Extension-host log parsed through `Scenario::Log::Segment`.
	Extension_Host_Log,

	/// Mountain development log startup lines.
	Mountain_Log,

	/// Size owner's typed `Hosted::Stage::Budget::Report`.
	Size_Report,

	/// OTLP JSON trace payloads captured from the existing `/v1/traces`
	/// emission (Mountain `lifecycle:*` spans, `mountain:lifecycle:phase`
	/// events, `land:mountain:session:start`, Cocoon `maincontext.*` spans).
	OTLP_Trace,
}

impl Source {

	/// Canonical label used in the catalog plan.
	pub fn As_Str(self) -> &'static str {
		match self {
			Source::Stage_Trace => "stage-trace",

			Source::Scenario_Report => "scenario-report",

			Source::Extension_Host_Log => "extension-host-log",

			Source::Mountain_Log => "mountain-log",

			Source::Size_Report => "size-report",

			Source::OTLP_Trace => "otlp-trace",
		}
	}
}

/// One addressable timestamp inside an OTLP trace payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OTLP_Point {

	/// The generated `land:<tier>:session:start` event of the Mountain tier
	/// (`Common::Generated::TelemetrySchema::SessionStartName`).
	Session_Start,

	/// A `mountain:lifecycle:phase` event selected by its `lifecycle.phase`
	/// attribute value (`setup`, `ready`, `restored`, `eventually`, `boot`).
	Lifecycle_Phase(&'static str),
}

impl OTLP_Point {

	/// Canonical label used in the catalog plan.
	pub fn Label(self) -> String {
		match self {
			OTLP_Point::Session_Start => {
				Common::Generated::TelemetrySchema::SessionStartName(
					Common::Telemetry::Tier::TelemetryTier::Mountain.AsStr(),
				)
			},

			OTLP_Point::Lifecycle_Phase(Phase) => {
				format!("{}@{Phase}", Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID())
			},
		}
	}
}

/// Typed value a benchmark row extracts from its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extract {

	/// Sum of every recorded stage wall time in a stage trace.
	Stage_Total_Wall,

	/// Maximum recorded peak memory in a stage trace.
	Stage_Peak_Memory,

	/// Scenario step durations whose ID equals or extends `Prefix`.
	Scenario_Step { Prefix: &'static str },

	/// Maximum extension activation latency from host start to activation.
	Extension_Activation,

	/// Startup-ready milliseconds parsed from Mountain development log lines.
	Mountain_Startup,

	/// Bytes summed over the size owner's report categories.
	Size_Categories { Categories: &'static [&'static str] },

	/// Duration in milliseconds of every span of the generated telemetry
	/// `Event` (`endTimeUnixNano - startTimeUnixNano`) in an OTLP trace
	/// payload; the event name comes from `Event::ID()`, never a hand string.
	OTLP_Span { Event: Common::Generated::TelemetrySchema::Event },

	/// Milliseconds from each `From` timestamp to the first `To` timestamp at
	/// or after it (and before the next `From`) in an OTLP trace payload.
	OTLP_Offset { From: OTLP_Point, To: OTLP_Point },

	/// Maximum latency in milliseconds from the extension-host start line to
	/// the last activation whose activation event equals `Event` (for example
	/// the `*` startup burst).
	Extension_Activation_Event { Event: &'static str },
}

impl Extract {

	/// Canonical label used in the catalog plan.
	pub fn Label(self) -> String {
		match self {
			Extract::Stage_Total_Wall => String::from("stage-total-wall"),

			Extract::Stage_Peak_Memory => String::from("stage-peak-memory"),

			Extract::Scenario_Step { Prefix } => {
				format!("scenario-step:{Prefix}")
			},

			Extract::Extension_Activation => {
				String::from("extension-activation")
			},

			Extract::Mountain_Startup => String::from("mountain-startup"),

			Extract::Size_Categories { Categories } => {
				format!("size-categories:{}", Categories.join("+"))
			},

			Extract::OTLP_Span { Event } => format!("otlp-span:{}", Event.ID()),

			Extract::OTLP_Offset { From, To } => {
				format!("otlp-offset:{}->{}", From.Label(), To.Label())
			},

			Extract::Extension_Activation_Event { Event } => {
				format!("extension-activation-event:{Event}")
			},
		}
	}
}

/// One portable benchmark definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Benchmark {

	/// Stable benchmark identifier used in reports and `--Sample ID=Path`.
	pub ID: &'static str,

	/// Performance dimension this row measures.
	pub Dimension: Dimension,

	/// Short human-readable title.
	pub Title: &'static str,

	/// What the benchmark measures and which existing owner produces it.
	pub Description: &'static str,

	/// Value unit (`milliseconds` or `bytes`).
	pub Unit: &'static str,

	/// Relative growth above baseline that counts as a regression, in basis
	/// points.
	pub Regression_Basis_Points: u32,

	/// Relative decline below baseline that counts as an improvement, in basis
	/// points.
	pub Improvement_Basis_Points: u32,

	/// Minimum samples before a comparison is meaningful.
	pub Minimum_Samples: usize,

	/// Existing trace owner the row reads.
	pub Source: Source,

	/// Typed value the row extracts from its source.
	pub Extract: Extract,
}

/// Validates one Benchmark row: ID is required.
pub fn Validate_Benchmark(Body: &Benchmark) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("PerformanceCoreBenchmark: ID is required"));
	}

	Ok(())
}

// Canonical PerformanceCoreBenchmark Container kind (`Body = Benchmark`).
Carrier::Define_Container_Kind!(
	BenchmarkKind,

	"PerformanceCoreBenchmark",

	Benchmark,

	Columns = [
		"ID",

		"Dimension",

		"Title",

		"Description",

		"Unit",

		"Regression_Basis_Points",

		"Improvement_Basis_Points",

		"Minimum_Samples",

		"Source",

		"Extract"
	],

	Validate = Validate_Benchmark
);

/// Canonical Container row for one Benchmark.
pub type BenchmarkContainer = Carrier::Row<BenchmarkKind>;

impl Benchmark {

	/// Wraps this Benchmark row as one canonical Container row.
	pub fn As_Container(&self) -> BenchmarkContainer {
		BenchmarkContainer::From_Body(
			format!("PerformanceCoreBenchmark:{}", self.ID),

			self.clone(),
		)
	}
}
