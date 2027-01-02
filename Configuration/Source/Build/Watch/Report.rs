//! # Build::Watch::Report: one watch-loop data type (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Watch::Report` struct and impl methods verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// Execution result of one change-driven watch cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Whether the cycle was a dry run.
	pub Dry_Run: bool,

	/// Number of affected stages selected by the plan.
	pub Stages: usize,

	/// The stage DAG outcome, absent when no stage ran or on a dry run.
	pub Pipeline: Option<crate::Build::Pipeline::Report::Struct>,

	/// Selected gate and validator outcome rows.
	pub Verification: Vec<crate::Gate::Outcome::GateOutcomeRow>,

	/// Selected test-suite summary.
	pub Tests: crate::Test::Impact::Summary,

	/// Whether every executed stage, selected check and selected suite passed.
	pub Passed: bool,

	/// Verification-cache prune outcome for this cycle, absent on dry/bypass
	/// runs.
	pub Verification_Prune: Option<crate::Test::Cache::Prune_Report>,

	/// Impact closure context for this cycle, when known: changed non-dry
	/// cycles carry the plan's closure from the one `Validate::Impact` owner;
	/// dry/unchanged/unavailable cycles leave it `None` (JSON null).
	pub Impact: Option<crate::Validate::Impact::Closure>,

	/// Additive `shard_provenance` report projection
	/// (`Provenance::Shard::Report_JSON`) snapshotted at the cycle root, when
	/// known; `None` projects as JSON null (dry/unchanged/unavailable).
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` report projection
	/// (`Validate::Certificate::Outcomes_JSON`) snapshotted at the cycle root,
	/// when known; `None` projects as JSON null.
	pub Certificate_Outcomes: Option<serde_json::Value>,
}

impl Struct {
	/// Machine-readable projection of one cycle (`Land.WatchReport/1`):
	/// schema tag, summary counters, nested pipeline report, selected
	/// verification outcomes, test summary, additive top-level `impact` when
	/// known, `verification_prune` when a cached non-dry cycle pruned and the
	/// carried `shard_provenance`/`certificate_outcomes` snapshots.
	pub fn To_JSON(&self) -> serde_json::Value {
		let Verification: Vec<serde_json::Value> = self
			.Verification
			.iter()
			.map(|Each| {
				serde_json::json!({
					"detail": Each.Detail,
					"name": Each.Name,
					"passed": Each.Passed,
				})
			})
			.collect();

		serde_json::json!({
			"certificate_outcomes": self.Certificate_Outcomes,
			"dry_run": self.Dry_Run,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"pipeline": self.Pipeline.as_ref().map(|Each| Each.To_JSON()),
			"schema": Report_Schema,
			"shard_provenance": self.Shard_Provenance,
			"stages": self.Stages,
			"tests": {
				"cached": self.Tests.Cached,
				"failed": self.Tests.Failed,
				"passed": self.Tests.Passed,
				"selected": self.Tests.Selected,
			},
			"verification": Verification,
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		})
	}

	/// Canonical JSON lines for this report owner: one `kind=watch` summary
	/// line (with additive `impact`/`verification_prune`/`shard_provenance`/
	/// `certificate_outcomes` context), one `kind=shard-provenance` line and
	/// one `kind=certificate-outcomes` line when the snapshot is present, one
	/// `kind=impact` line when `Report::Impact` is present, then one
	/// `kind=watch-verification` line per selected outcome in report order.
	pub fn To_JSONL(&self) -> String {
		let mut Out = String::new();

		let Summary = serde_json::json!({
			"certificate_outcomes": self.Certificate_Outcomes,
			"dry_run": self.Dry_Run,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"pipeline": self.Pipeline.as_ref().map(|Each| Each.To_JSON()),
			"schema": Report_Schema,
			"shard_provenance": self.Shard_Provenance,
			"stages": self.Stages,
			"tests": {
				"cached": self.Tests.Cached,
				"failed": self.Tests.Failed,
				"passed": self.Tests.Passed,
				"selected": self.Tests.Selected,
			},
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		});

		if let Some(Line) =
			crate::Performance::Metrics::Render::Line::Fn("watch", Summary)
		{
			Out.push_str(&Line);

			Out.push('\n');
		}

		if let Some(Shard) = &self.Shard_Provenance {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"certificate-outcomes",
				serde_json::json!({ "certificate_outcomes": Certificate }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Impact) = &self.Impact {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"impact",
				serde_json::json!({ "impact": Impact.To_JSON() }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		for Each in &self.Verification {
			let Value = serde_json::json!({
				"detail": Each.Detail,
				"name": Each.Name,
				"passed": Each.Passed,
			});

			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"watch-verification",
				Value,
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		Out
	}

	/// Print the cycle report as deterministic `WATCH` lines; `Quiet` prints
	/// only the summary line.
	pub fn Print(&self, Quiet: bool) {
		println!(
			"WATCH  cycle passed={} dry-run={} stages={} verification={} tests={}/{} cached={} failed={}",
			self.Passed,
			self.Dry_Run,
			self.Stages,
			self.Verification.len(),
			self.Tests.Passed,
			self.Tests.Selected,
			self.Tests.Cached,
			self.Tests.Failed,
		);

		if Quiet {
			return;
		}

		if let Some(Pipeline) = &self.Pipeline {
			println!("WATCH  pipeline {}", Pipeline.Summary());
		}

		if let Some(Impact) = &self.Impact {
			println!(
				"WATCH  impact mode={} owners={} fact-families={} producers={} artifacts={} stages={} shards={} cross-owner={} cross-shard={}",
				Impact.Mode.Label(),
				Impact.Owners.len(),
				Impact.Fact_Families.len(),
				Impact.Producers.len(),
				Impact.Artifacts.len(),
				Impact.Stages.len(),
				Impact.Shards.len(),
				Impact.Cross_Owner.len(),
				Impact.Cross_Shard.len(),
			);
		}

		for Each in &self.Verification {
			println!(
				"WATCH  verification {} {} :: {}",
				match Each.Passed {
					true => "pass",
					false => "fail",
				},
				Each.Name,
				Each.Detail
			);
		}

		if let Some(Prune) = &self.Verification_Prune {
			println!("WATCH  verification-prune {}", Prune.Summary());
		}

		if let Some(Shard) = &self.Shard_Provenance {
			println!(
				"WATCH  shard-provenance roots={} shard_outcomes={} certificate_outcomes={} certificate_cache={}",
				Shard["shards"].as_array().map(Vec::len).unwrap_or(0),
				Shard["shard_outcomes"].as_array().map(Vec::len).unwrap_or(0),
				Shard["certificate_outcomes"]
					.as_array()
					.map(Vec::len)
					.unwrap_or(0),
				Shard["certificate_cache"].is_null() == false,
			);
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			println!(
				"WATCH  certificate-outcomes rows={} collector={}",
				Certificate["outcomes"].as_array().map(Vec::len).unwrap_or(0),
				Certificate["collector"].is_null() == false,
			);
		}
	}
}


use super::Report_Schema::Const as Report_Schema;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
