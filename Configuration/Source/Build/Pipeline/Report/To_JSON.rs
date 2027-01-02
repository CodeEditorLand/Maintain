//! # Build::Pipeline::Report::To_JSON: Machine-readable projection of this
//! report owner (`Build::Pipeline` stages, status, cache decision, rebuild
//! reason and savings, plus additive
//! `impact`/`verification_prune`/`shard_provenance`/ `certificate_outcomes`
//! context when present).

impl super::Struct {
	/// Machine-readable projection of this report owner (`Build::Pipeline`
	/// stages, status, cache decision, rebuild reason and savings, plus
	/// additive `impact`/`verification_prune`/`shard_provenance`/
	/// `certificate_outcomes` context when present).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Stages: Vec<serde_json::Value> = self
			.Stages
			.iter()
			.map(|Each| {
				serde_json::json!({
					"cache": Each.Cache.map(|Value| Value.As_Str()),
					"changed": Each.Changed,
					"detail": Each.Detail,
					"id": Each.ID,
					"stage": Each.Stage.ID(),
					"status": Each.Status.Label(),
					"why": Each.Why.map(|Value| Value.As_Str()),
				})
			})
			.collect();

		serde_json::json!({
			"bypass": self.Bypass,
			"certificate_outcomes": self.Certificate_Outcomes,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"savings": self.Cache_Savings(),
			"selection": self.Selection.map(|Each| Each.Label()),
			"shard_provenance": self.Shard_Provenance,
			"stages": Stages,
			"summary": self.Summary(),
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		})
	}
}

use crate::Build::Pipeline::{
	Selection::Enum as Selection,
	Stage::Enum as Stage,
	Status::Enum as Status,
};
