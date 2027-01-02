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
//!
//! ## Limits
//!
//! - Builds only temporary fixtures through `TestSupport::Scratch`; it does
//!   not measure the real workspace or write `Target`.
//!
//! Test harness: `Support` (`Budget_Row`, `Temporary`) holds the shared
//! helpers; each leaf imports them in its footer.
//!
//! The target is a router: `Catalog`, `Evaluate`, `Gate`, `Metrics`, `Stage`,
//! `Support` and `Trace` declare one module per leaf.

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

#[path = "Performance/Catalog.rs"]
pub mod Catalog;

#[path = "Performance/Evaluate.rs"]
pub mod Evaluate;

#[path = "Performance/Gate.rs"]
pub mod Gate;

#[path = "Performance/Metrics.rs"]
pub mod Metrics;

#[path = "Performance/Stage.rs"]
pub mod Stage;

#[path = "Performance/Support.rs"]
pub mod Support;

#[path = "Performance/Trace.rs"]
pub mod Trace;
