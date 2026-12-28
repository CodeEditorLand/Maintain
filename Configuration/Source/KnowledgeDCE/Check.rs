//! # KnowledgeDCE::Check: recompute in memory and compare against disk
//!
//! ## Contract
//!
//! - `Fn(Root, RunResult) -> Freshness`: compare `Plan.json`,
//!   `Certificate.json`, `State.json` (plan/certificate digests and every stage
//!   key) and the generated `RouteDispatch.ts` against the recomputed machine
//!   result; report one problem string per stale or missing artifact.
//! - `MUST NOT` write anything.
//!
//! ## Limits
//!
//! - Reads the artifacts from disk again rather than trusting the run's own
//!   write flags, so `--Check` works without a prior write pass.

use std::path::Path;

use super::{
	Contract::{ArtifactDirectory, Join, RouteDispatchGenerated},
	JSON::SHA256,
	Run::{ReadState, RunOutcome},
};

/// The freshness verdict of one `--Check` run.
#[derive(Clone, Debug)]
pub struct Freshness {
	pub Fresh:bool,

	pub Problems:Vec<String>,
}

/// Compare the on-disk artifacts against the recomputed result.
pub fn Fn(Root:&Path, RunResult:&RunOutcome) -> Freshness {
	let mut Problems:Vec<String> = Vec::new();

	let ArtifactRoot = Join(Root, ArtifactDirectory);

	let Plan_Path = ArtifactRoot.join("Plan.json");

	match std::fs::read_to_string(&Plan_Path) {
		Err(_) => Problems.push("Plan.json is missing".to_string()),

		Ok(Text) => {
			let Expected = RunResult
				.State
				.get("PlanDigest")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			if SHA256(&Text) != Expected {
				Problems.push(
					"Plan.json is stale: its digest does not match the recomputed plan"
						.to_string(),
				);
			}
		},
	}

	let Certificate_Path = ArtifactRoot.join("Certificate.json");

	match std::fs::read_to_string(&Certificate_Path) {
		Err(_) => Problems.push("Certificate.json is missing".to_string()),

		Ok(Text) => {
			let Expected = RunResult
				.State
				.get("CertificateDigest")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			if SHA256(&Text) != Expected {
				Problems.push(
					"Certificate.json is stale: its digest does not match the recomputed certificate"
						.to_string(),
				);
			}
		},
	}

	match ReadState(Root) {
		None => {
			Problems.push("State.json is missing or unreadable".to_string())
		},

		Some(State) => {
			let Expected_Plan = RunResult
				.State
				.get("PlanDigest")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			if State.get("PlanDigest").and_then(serde_json::Value::as_str)
				!= Some(Expected_Plan)
			{
				Problems.push(
					"State.json PlanDigest does not match the recomputed plan"
						.to_string(),
				);
			}

			let Expected_Certificate = RunResult
				.State
				.get("CertificateDigest")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			if State
				.get("CertificateDigest")
				.and_then(serde_json::Value::as_str)
				!= Some(Expected_Certificate)
			{
				Problems.push(
					"State.json CertificateDigest does not match the recomputed certificate"
						.to_string(),
				);
			}

			let Recorded_Stages = State
				.get("Stages")
				.and_then(serde_json::Value::as_array)
				.cloned()
				.unwrap_or_default();

			for Stage in &RunResult.Stages {
				let Recorded = Recorded_Stages.iter().find(|Each| {
					Each.get("Name").and_then(serde_json::Value::as_str)
						== Some(Stage.Name.as_str())
				});

				let Recorded_Key = Recorded
					.and_then(|Each| Each.get("Key"))
					.and_then(serde_json::Value::as_str);

				if Recorded_Key != Some(Stage.Key.as_str()) {
					Problems.push(format!(
						"stage '{}' is stale: recorded key {} != recomputed {}",
						Stage.Name,
						Recorded_Key.unwrap_or("<none>"),
						Stage.Key
					));
				}
			}
		},
	}

	let Route_Path = Join(Root, RouteDispatchGenerated);

	match std::fs::read_to_string(&Route_Path) {
		Err(_) => Problems.push(format!("{RouteDispatchGenerated} is missing")),

		Ok(Text) => {
			if Text != RunResult.Texts.RouteDispatch {
				Problems.push(format!(
					"{RouteDispatchGenerated} is stale: it does not match the generated helper"
				));
			}
		},
	}

	Freshness { Fresh:Problems.is_empty(), Problems }
}
