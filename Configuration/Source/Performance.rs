//! # Performance: portable relative performance budgets, benchmarks and regression gate
//!
//! ## Contract
//!
//! - `PerformanceCore::Catalog`: the one typed benchmark table for cold/warm
//!   build, incremental change-to-package, startup, extension activation, IPC
//!   round-trip, peak memory and generated/bundle size; every row carries a
//!   relative basis-point tolerance, a minimum sample count and the existing
//!   trace source it reads.
//! - `Trace`: extracts benchmark samples from existing owners only -
//!   `Hosted::Stage` trace JSONL, `Scenario::Report` reports,
//!   `Scenario::Log::Segment` extension-host logs, Mountain startup log lines,
//!   OTLP trace payloads captured from the existing Mountain/Cocoon
//!   `otel_span!`/`otel_event!` emission (`/v1/traces`) and the typed
//!   `Ownership::Size::Model::Report` owned by the size-budget task.
//! - `PerformanceCore::Evaluate`: compares baseline and measured samples
//!   through `Hosted::Stage::Budget::Policy` and reports meaningful regressions
//!   only (relative ratios, never host-specific absolute ceilings).
//! - `PerformanceCore::Contract`, `PerformanceCore::Model` and
//!   `PerformanceCore::Store`: the report schema/slot vocabulary, typed
//!   dimensions/sources and the stage-cache store shared by `Command`, `Gate`
//!   and `Metrics`.
//! - `Gate`: validates the catalog and evaluates the recorded
//!   `performance/report` stage-cache entry against `performance/baseline` when
//!   present; missing recorded traces are not regressions, malformed reports
//!   and meaningful regressions fail.
//! - `Command`: the `Maintain Performance` verb; records samples from existing
//!   trace files, accepts a baseline and checks for regressions without
//!   launching builds or creating a parallel benchmark orchestrator.
//! - `Metrics`: one observability projection over existing
//!   cache/stage/fact-scan/ selection/execution telemetry
//!   (`land.performance.metrics/1`), with JSON/JSONL rendering, typed
//!   `metrics-report`/`metrics-baseline` storage in the same `performance`
//!   cache namespace and portable relative budgets in `Metrics::Budget`;
//!   `Gate::Check` and `Command --Check` evaluate the stored metrics report
//!   against the stored baseline when both exist.
//! - Structured traces live in `Hosted::Stage` (`Render_Trace`/`Parse_Trace`/
//!   `Write_Trace`/`Read_Trace`) and structured reports live in
//!   `Hosted::Stage::Budget::Report` (`land.performance.report/1`); this module
//!   never creates a second trace/report schema, cache, table or inventory.
//!   Reports are stored through the existing `Hosted::Stage::Cache` manager in
//!   the `performance` namespace (`performance/report`,
//!   `performance/baseline`).
//!
//! ## Limits
//!
//! - Measurement is deferred under the build hold; `Command` only consumes
//!   traces/reports produced by existing owners.
//! - Generated/bundle size measurement and baselines remain owned by task-103;
//!   this module sums their typed `Ownership::Size::Model::Report` categories
//!   (`generated-rust`/`generated-typescript`/`manifest`, `bundle`/`package`)
//!   rather than maintaining a size table.
//! - Ratios compare same-benchmark baseline and measured samples; a missing
//!   baseline or too few samples is `Incomparable`, never a regression.

pub mod Command;

pub mod Gate;

pub mod Metrics;

pub mod Trace;
