//! # Scenario::Runner::RunResult: one finished scenario run
//!
//! ## Contract
//!
//! - `Struct`: one finished scenario run: the generic
//!   `land.scenario-runner.report/1` report and structured artifacts.
//! - `As_Container`: wraps this row as the canonical `ScenarioRun_Result`
//!   Container row (`Type`).
//!
//! ## Limits
//!
//! - A plain data shape; `Runner::Entry::Run_Steps::Fn` fills it.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

/// One finished scenario run.
#[derive(Clone)]
pub struct Struct {
	/// The generic `land.scenario-runner.report/1` report.
	pub Report: Report::Report,

	/// Structured artifacts steps recorded.
	pub Artifacts: BBTreeMap<String, Value>,
}

// Canonical ScenarioRun_Result Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	Kind,
	"ScenarioRun_Result",
	Struct,
	Columns = ["Report", "Artifacts"]
);

/// Canonical Container row for one Run_Result.
pub type Type = Carrier::Row<Kind>;

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::Report;
