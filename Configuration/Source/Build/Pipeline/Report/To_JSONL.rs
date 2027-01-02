//! # Build::Pipeline::Report::To_JSONL: Canonical JSON lines for this report
//! owner: one `kind=stage` line per stage outcome, one `kind=savings` line
//! carrying savings plus additive
//! `impact`/`verification_prune`/`shard_provenance`/`certificate_outcomes`
//! context, then one `kind=shard-provenance` and one
//! `kind=certificate-outcomes` line when the corresponding snapshot is present.

impl super::Struct {
	/// Canonical JSON lines for this report owner: one `kind=stage` line per
	/// stage outcome, one `kind=savings` line carrying savings plus additive
	/// `impact`/`verification_prune`/`shard_provenance`/`certificate_outcomes`
	/// context, then one `kind=shard-provenance` and one
	/// `kind=certificate-outcomes` line when the corresponding snapshot is
	/// present.
	pub fn To_JSONL(&self) -> String {
		let mut Out = String::new();

		for Stage in &self.Stages {
			let Value = serde_json::json!({
				"cache": Stage.Cache.map(|Value| Value.As_Str()),
				"changed": Stage.Changed,
				"detail": Stage.Detail,
				"id": Stage.ID,
				"kind": "stage",
				"stage": Stage.Stage.ID(),
				"status": Stage.Status.Label(),
				"why": Stage.Why.map(|Value| Value.As_Str()),
			});

			if let Some(Line) =
				crate::Performance::Metrics::Render::Line::Fn("stage", Value)
			{
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		let Savings = serde_json::json!({
			"bypass": self.Bypass,
			"certificate_outcomes": self.Certificate_Outcomes,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"savings": self.Cache_Savings(),
			"shard_provenance": self.Shard_Provenance,
			"summary": self.Summary(),
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		});

		if let Some(Line) =
			crate::Performance::Metrics::Render::Line::Fn("savings", Savings)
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

		Out
	}
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
	Status::Enum as Status,
};
