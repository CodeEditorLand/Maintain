//! # Performance::Metrics::Pipeline::Savings: typed per-run pipeline savings counts
//!
//! ## Contract
//!
//! - `Struct`: typed per-run pipeline stage status and cache-decision savings (`Stages`, `Ran`, `Resumed`, `Failed`, `Hits`, `Misses`, `Repairs`, `Skips`, `Uncached`); `From_Rows` folds one run's stage outcome rows.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Typed per-run pipeline stage status and cache-decision savings: the one
/// aggregation behind `Stage::Outcome_Savings::Fn`, `Pipeline::Row::Struct` and
/// `Build::Pipeline::Report::Cache_Savings`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub struct Struct {
	pub Stages: u64,

	pub Ran: u64,

	pub Resumed: u64,

	pub Failed: u64,

	pub Hits: u64,

	pub Misses: u64,

	pub Repairs: u64,

	pub Skips: u64,

	pub Uncached: u64,
}

impl Struct {
	/// Fold one run's stage outcome rows into status and cache-decision counts.
	pub fn From_Rows(Rows: &[Stage_Outcome_Row]) -> Self {
		let mut Counts = Stage_Cache_Counts::default();

		let mut Stages = 0u64;

		let mut Ran = 0u64;

		let mut Resumed = 0u64;

		let mut Failed = 0u64;

		for Row in Rows {
			Stages += 1;

			if let Some(Cache) = Row.Cache {
				Counts.Observe(Cache);
			}

			if Row.Ran {
				Ran += 1;
			}

			if Row.Resumed {
				Resumed += 1;
			}

			if Row.Failed {
				Failed += 1;
			}
		}

		Struct {
			Stages,

			Ran,

			Resumed,

			Failed,

			Hits: Counts.Hits.Value(),

			Misses: Counts.Misses.Value(),

			Repairs: Counts.Repairs.Value(),

			Skips: Counts.Skips.Value(),

			Uncached: Counts.Uncached.Value(),
		}
	}
}

use crate::Performance::Metrics::Stage::Cache_Counts::Struct as Stage_Cache_Counts;
use crate::Performance::Metrics::Stage::Outcome_Row::Struct as Stage_Outcome_Row;
