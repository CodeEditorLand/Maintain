//! # Performance::Metrics::Stage::Cache_Counts: cache-decision counts shared by every stage-savings projection
//!
//! ## Contract
//!
//! - `Struct`: cache-decision counts (`Hits`, `Repairs`, `Misses`, `Skips`,
//!   `Uncached`, `Failed`) shared by every stage-savings projection; `Observe`
//!   counts one decision and `Add_Row` adds one aggregated stage row.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Cache-decision counts shared by every stage-savings projection (every count
/// is a ContainerCount; 1 stage run = 1 C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Stage runs whose cache outcome was `Hit`.
	pub Hits: ContainerCount,

	/// Stage runs whose cache outcome was `Repair`.
	pub Repairs: ContainerCount,

	/// Stage runs whose cache outcome was `Miss`.
	pub Misses: ContainerCount,

	/// Stage runs whose cache outcome was `Skip`.
	pub Skips: ContainerCount,

	/// Stage runs whose cache outcome was `Uncached`.
	pub Uncached: ContainerCount,

	/// Stage runs that did not complete successfully.
	pub Failed: ContainerCount,
}

impl Struct {
	/// Count one cache decision.
	pub fn Observe(&mut self, Cache: Hosted::Stage::Cache_Status) {
		match Cache {
			Hosted::Stage::Cache_Status::Hit => {
				self.Hits += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Repair => {
				self.Repairs += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Miss => {
				self.Misses += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Skip => {
				self.Skips += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Uncached => {
				self.Uncached += ContainerCount::One()
			},
		}
	}

	/// Add one aggregated stage row's counts.
	pub fn Add_Row(&mut self, Row: &Stage_Row) {
		self.Hits += ContainerCount::New(Row.Hits);

		self.Repairs += ContainerCount::New(Row.Repairs);

		self.Misses += ContainerCount::New(Row.Misses);

		self.Skips += ContainerCount::New(Row.Skips);

		self.Uncached += ContainerCount::New(Row.Uncached);

		self.Failed += ContainerCount::New(Row.Failed);
	}
}

use Common::Notice::ContainerCount;

use crate::Performance::Metrics::Stage::Row::Struct as Stage_Row;
