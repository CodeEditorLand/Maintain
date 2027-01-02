//! # Performance::Metrics::Budget: portable relative budgets over unified cache and regeneration metrics
//!
//! ## Contract
//!
//! - `Row::Struct`: one closed budget row (`ID`, `Title`, `Unit`,
//!   `Regression_Basis_Points`, `Improvement_Basis_Points`); every threshold is
//!   relative basis points, never an absolute time, byte or count ceiling.
//! - `Rows::Fn()`: the one budget table covering cache effectiveness,
//!   why-rebuilt reasons, stage timings/failures, fact scan deltas,
//!   Gate/Validate selection savings and Impact closure counts, test suite
//!   cache misses/uncached runs/failed reruns/rebuild wall time/executed suites
//!   and shard-parallel failures, documentation/package/ gate/validate reuse,
//!   package prune/invalidation snapshots, execution lane pressure, compaction
//!   decisions and build fan-out. A row whose telemetry is absent is
//!   `Incomparable`, never a regression.
//! - `Validate::Fn()`: structural findings for empty/duplicate IDs, empty
//!   titles or units and non-positive tolerances.
//! - `Value::Fn(&Report, ID) -> Option<u64>`: the measured value of one budget
//!   ID, when its source telemetry is present in the report; a missing optional
//!   owner or an empty stage trace contributes no value and stays
//!   `Incomparable`, never a regression.
//! - `Measure::Fn(&Report) -> BBTreeMap<String, u64>`: extracts every metric
//!   whose source telemetry is present in the report; a missing optional owner
//!   (cache/fact scan/selection/execution) or an empty stage trace contributes
//!   no value and stays `Incomparable`, never a regression.
//! - `Evaluate::Fn(&Report, &Baseline) -> Vec<Result_Row::Struct>`: compares
//!   each measured value with the baseline through
//!   `Hosted::Stage::Budget::Policy::Evaluate` (single paired value, one sample
//!   each); absent baseline or measured values yield `Evaluation: None`.
//! - `Check::Fn(&Report, &Baseline) -> Result<(), String>`: fails only when a
//!   row is `Regressed`, naming the metric, baseline, measured, ratio and
//!   tolerance.
//! - `Evaluate_JSON::Fn(&Report, &Baseline) -> serde_json::Value` /
//!   `Evaluate_JSONL::Fn(&Report, &Baseline) -> String`: additive deterministic
//!   budget-verdict exports (`Land.PerformanceBudgetVerdicts/1`); JSON carries
//!   `rows` in `Rows::Fn()` order (`id`, `unit`, `baseline`, `measured` and
//!   `evaluation` when present) plus a verdict `summary` (`rows`, `evaluated`,
//!   `comparable`, `improved`, `within`, `regressed`, `incomparable`), and
//!   JSONL emits one `kind=budget` line per row through the shared
//!   `Performance::Metrics::Render::Line::Fn`. Rows without telemetry keep
//!   `evaluation: null` and count as `incomparable`, never a regression;
//!   `Evaluate::Fn`/`Check::Fn` behavior and text output are unchanged.
//! - `MUST` reuse `Hosted::Stage::Budget` for every comparison; no second
//!   threshold table or host-specific claim.
//!
//! ## Limits
//!
//! - Metrics are cost-like (lower is better): counts, wall milliseconds, bytes
//!   and basis-point ratios, so growth is a regression. Hit counts are
//!   expressed through their complementary miss/executed counts.
//! - A zero baseline is `Incomparable` under the shared policy; record a
//!   non-zero baseline before relying on a row as a regression guard.
//!
//! Schema index: `Check`, `Evaluate`, `Evaluate_JSON`, `Evaluate_JSONL`,
//! `Measure`, `Result_Row`, `Row`, `Rows`, `Validate`, `Value` and
//! `Verdicts_Schema` declare one module per semantic leaf; each leaf is
//! reached path-qualified (`Budget::Value::Fn`, `Budget::Row::Struct`,
//! `Budget::Verdicts_Schema::Const`, ...). `Support` declares the private
//! helper leaves (`Evaluation_JSON`, `Layout_Sum`, `Row_JSON`,
//! `Stage_Prefix_Misses`, `Stage_Sum`, `Why_Count`) shared by the value and
//! verdict projections.

pub mod Check;

pub mod Evaluate;

pub mod Evaluate_JSON;

pub mod Evaluate_JSONL;

pub mod Measure;

pub mod Result_Row;

pub mod Row;

pub mod Rows;

pub(crate) mod Support;

pub mod Validate;

pub mod Value;

pub mod Verdicts_Schema;

#[cfg(test)]
mod Test;
