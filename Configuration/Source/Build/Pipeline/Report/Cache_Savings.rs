//! # Build::Pipeline::Report::Cache_Savings: Cache reuse savings over this run:
//! stage status counts and per-stage checkpoint cache decisions. Delegates to
//! the one shared `Performance::Metrics::Stage::Outcome_Savings::Fn`
//! aggregation.

impl super::Struct {
	/// Cache reuse savings over this run: stage status counts and per-stage
	/// checkpoint cache decisions. Delegates to the one shared
	/// `Performance::Metrics::Stage::Outcome_Savings::Fn` aggregation.
	pub fn Cache_Savings(&self) -> serde_json::Value {
		let Rows: Vec<crate::Performance::Metrics::Stage::Outcome_Row::Struct> =
			self.Stages
				.iter()
				.map(|Each| {
					crate::Performance::Metrics::Stage::Outcome_Row::Struct {
						Cache: Each.Cache,

						Ran: Each.Status == Status::Ran,

						Resumed: Each.Status == Status::Resumed,

						Failed: Each.Status == Status::Failed,
					}
				})
				.collect();

		crate::Performance::Metrics::Stage::Outcome_Savings::Fn(&Rows)
	}
}

use crate::Build::Pipeline::{
	Status::Enum as Status,
};
