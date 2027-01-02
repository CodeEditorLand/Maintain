//! # Build::Watch::Plan: one watch-loop data type (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Watch::Plan` struct and impl methods verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One deterministic change-driven incremental plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Normalized changed paths the plan is based on.
	pub Changed: Vec<String>,

	/// Dropped events or paths from the batch.
	pub Dropped: usize,

	/// Owners that contain changed files, in registry order.
	pub Owners: Vec<String>,

	/// Owner labels affected by the impact closure.
	pub Impact_Owners: Vec<String>,

	/// Fact families fed by the changed files or selected ledger rows.
	pub Fact_Families: Vec<String>,

	/// Generated artifacts of the impacted producers and families.
	pub Artifacts: Vec<String>,

	/// Generation-ledger rows selected or reached by the closure.
	pub Producers: Vec<String>,

	/// Changed files no metadata row maps.
	pub Unmapped: Vec<String>,

	/// Knowledge shards affected by the impact closure, in `Store::Shard`
	/// order.
	pub Shards: Vec<String>,

	/// Cross-owner invalidation edges.
	pub Cross_Owner: Vec<crate::Validate::Impact::Cross::Edge>,

	/// Cross-shard invalidation edges.
	pub Cross_Shard: Vec<crate::Validate::Impact::Cross::Edge>,

	/// Deterministic impact closure reasons.
	pub Impact_Reasons: Vec<String>,

	/// Affected regeneration stages in DAG order.
	pub Stages: Vec<Stage_Work>,

	/// The shared verification selection over owners, validators, gates,
	/// rows, anchors, scenarios, probes and knowledge shards.
	pub Verification: crate::Validate::Select::Plan,

	/// The shared test-impact selection over Rust, vitest and TypeScript
	/// suites and negative controls.
	pub Tests: crate::Test::Impact::Plan,

	/// Whether an unmapped changed file forced the complete fallback.
	pub Full_Fallback: bool,

	/// Plan notes.
	pub Notes: Vec<String>,
}

impl Struct {
	/// Whether no changed path was supplied and nothing is impacted.
	pub fn Is_Unchanged(&self) -> bool { self.Changed.is_empty() }

	/// The selected semantic checkpoint keys in DAG order.
	pub fn Stage_Keys(&self) -> Vec<String> {
		self.Stages.iter().map(|Each| Each.Key.clone()).collect()
	}

	/// The selected semantic stage ids in DAG order.
	pub fn Stage_IDs(&self) -> Vec<String> {
		self.Stages.iter().map(|Each| Each.Stage.ID().to_string()).collect()
	}

	/// The selected validator names in registry order.
	pub fn Validator_Names(&self) -> Vec<String> {
		self.Verification.Validator_Names()
	}

	/// The selected gate names in selection order.
	pub fn Gate_Names(&self) -> Vec<String> {
		self.Verification.Gates.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// The selected built-in scenario ids in builtin order.
	pub fn Scenario_Names(&self) -> Vec<String> {
		self.Verification
			.Scenarios
			.iter()
			.map(|Each| Each.Name.clone())
			.collect()
	}

	/// The selected knowledge shard names in `Store::Shard::All` order.
	pub fn Shard_Names(&self) -> Vec<String> {
		self.Verification.Shards.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// The impacted knowledge shard names from the impact closure, in
	/// `Store::Shard::All` order.
	pub fn Closure_Shard_Names(&self) -> Vec<String> { self.Shards.clone() }

	/// Whether this plan bypasses stage and scenario caches: an unmapped
	/// changed file (`Full_Fallback`) or a full verification selection
	/// (`Validate::Select::Mode::Full` / `Full_Fallback`, as used by
	/// `--Full` / `--Release`). One predicate shared by the stage runner
	/// (`Build::Pipeline::Execution::Run_Stages_Full_Deferred::Fn`), the scenario runner and
	/// the verification cache maintenance hooks
	/// (`Invalidate_Plan`/`Prune_Plan`).
	pub fn Bypasses_Cache(&self) -> bool {
		self.Full_Fallback
			|| matches!(
				self.Verification.Mode,
				crate::Validate::Select::Mode::Full
					| crate::Validate::Select::Mode::Full_Fallback
			)
	}

	/// The typed Impact closure this plan carries, for shared metrics and
	/// report projections.
	pub fn Impact_Closure(&self) -> crate::Validate::Impact::Closure {
		crate::Validate::Impact::Closure {
			Mode: self.Verification.Mode,

			Full_Fallback: self.Full_Fallback,

			Owners: self.Impact_Owners.clone(),

			Fact_Families: self.Fact_Families.clone(),

			Producers: self.Producers.clone(),

			Artifacts: self.Artifacts.clone(),

			Stages: self
				.Stages
				.iter()
				.map(|Each| Each.Stage.ID().to_string())
				.collect(),

			Shards: self.Shards.clone(),

			Cross_Owner: self.Cross_Owner.clone(),

			Cross_Shard: self.Cross_Shard.clone(),

			Reasons: self.Impact_Reasons.clone(),
		}
	}

	/// The serialized plan (`Land.WatchPlan/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Stages: Vec<serde_json::Value> = self
			.Stages
			.iter()
			.map(|Each| {
				serde_json::json!({
					"id": Each.Stage.ID(),
					"key": Each.Key,
					"label": Each.Stage.Label(),
					"order": Each.Stage.Order(),
					"reasons": Each.Reasons,
				})
			})
			.collect();

		let Cross_Owner: Vec<serde_json::Value> =
			self.Cross_Owner.iter().map(|Each| Each.To_JSON()).collect();

		let Cross_Shard: Vec<serde_json::Value> =
			self.Cross_Shard.iter().map(|Each| Each.To_JSON()).collect();

		serde_json::json!({
				"artifacts": self.Artifacts,
				"bypass_cache": self.Bypasses_Cache(),
				"changed": self.Changed,
				"closure_shards": self.Shards,
				"cross_owner": Cross_Owner,
				"cross_shard": Cross_Shard,
				"dropped": self.Dropped,
				"fact_families": self.Fact_Families,
				"full_fallback": self.Full_Fallback,
				"impact": self.Impact_Closure().To_JSON(),
				"impact_owners": self.Impact_Owners,
			"notes": self.Notes,
			"owners": self.Owners,
			"probes": self.Verification.Probes.iter().map(|Each| Each.Name.clone()).collect::<Vec<String>>(),
			"producers": self.Producers,
			"reasons": self.Impact_Reasons,
			"scenarios": self.Scenario_Names(),
			"schema": Schema,
			"shards": self.Shard_Names(),
			"stages": Stages,
			"tests": self.Tests.To_JSON(),
			"unmapped": self.Unmapped,
			"verification": self.Verification.To_JSON(),
		})
	}

	/// Print the plan as deterministic `WATCH` lines; `Quiet` prints only the
	/// summary line. Non-quiet output includes the impact closure reasons
	/// (`WATCH  reason <Reason>`) after the shard lines.
	pub fn Print(&self, Quiet: bool) {
		let Mode = match self.Is_Unchanged() {
			true => "unchanged",

			false => {
				match self.Full_Fallback {
					true => "full-fallback",

					false => "selected",
				}
			},
		};

		println!(
			"WATCH  mode={} changed={} dropped={} owners={} fact-families={} producers={} artifacts={} stages={} shards={} validators={} gates={} tests={}",
			Mode,
			self.Changed.len(),
			self.Dropped,
			self.Owners.len(),
			self.Fact_Families.len(),
			self.Producers.len(),
			self.Artifacts.len(),
			self.Stages.len(),
			self.Shards.len(),
			self.Verification.Validators.len(),
			self.Verification.Gates.len(),
			self.Tests.Suites.len()
		);

		if Quiet {
			return;
		}

		for Note in &self.Notes {
			println!("WATCH  note :: {Note}");
		}

		for Owner in &self.Owners {
			println!("WATCH  owner {Owner}");
		}

		for Owner in &self.Impact_Owners {
			println!("WATCH  impact-owner {Owner}");
		}

		for Edge in &self.Cross_Owner {
			println!(
				"WATCH  cross-owner {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Edge in &self.Cross_Shard {
			println!(
				"WATCH  cross-shard {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Family in &self.Fact_Families {
			println!("WATCH  fact-family {Family}");
		}

		for Producer in &self.Producers {
			println!("WATCH  producer {Producer}");
		}

		for Artifact in &self.Artifacts {
			println!("WATCH  artifact {Artifact}");
		}

		for Unmapped in &self.Unmapped {
			println!("WATCH  unmapped {Unmapped}");
		}

		for Each in &self.Stages {
			println!(
				"WATCH  stage {} [{}] :: {}",
				Each.Stage.ID(),
				Each.Key,
				Each.Reasons.join("; ")
			);
		}

		for Shard in &self.Shards {
			println!("WATCH  shard {Shard}");
		}

		for Reason in &self.Impact_Reasons {
			println!("WATCH  reason {Reason}");
		}

		for Each in &self.Verification.Validators {
			println!(
				"WATCH  validator {} :: {}",
				Each.Name,
				Each.Reasons.join("; ")
			);
		}

		for Each in &self.Verification.Gates {
			println!(
				"WATCH  gate {} :: {}",
				Each.Name,
				Each.Reasons.join("; ")
			);
		}

		for Each in &self.Tests.Suites {
			println!(
				"WATCH  test {} {} :: {}",
				Each.Kind.Label(),
				Each.Name,
				Each.Reasons.join("; ")
			);
		}
	}
}


use super::Schema::Const as Schema;
use super::Stage_Work::Struct as Stage_Work;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
