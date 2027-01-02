//! # Performance::Metrics::Selection::Impact: Impact closure counts
//!
//! ## Contract
//!
//! - `Struct`: impact closure counts projected from `Validate::Impact::Closure`
//!   (every count is a ContainerCount); `From_Closure` projects one closure.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Impact closure counts projected from `Validate::Impact::Closure` (every
/// count is a ContainerCount; 1 entry = 1 C).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Impact closure mode label (`full`, `selected`, `fallback`,
	/// `unchanged`).
	pub Mode: String,

	/// Whether the selection owner fell back to the full matrix.
	pub Full_Fallback: bool,

	pub Owners: ContainerCount,

	pub Fact_Families: ContainerCount,

	pub Producers: ContainerCount,

	pub Artifacts: ContainerCount,

	pub Stages: ContainerCount,

	pub Shards: ContainerCount,

	pub Cross_Owner: ContainerCount,

	pub Cross_Shard: ContainerCount,

	pub Reasons: ContainerCount,

	/// Sum of every closure count except `Reasons`.
	pub Total: ContainerCount,
}

impl Struct {
	/// Project the counts of one Impact closure.
	pub fn From_Closure(Closure: &crate::Validate::Impact::Closure) -> Self {
		let Owners = ContainerCount::New(Closure.Owners.len() as u64);

		let Fact_Families =
			ContainerCount::New(Closure.Fact_Families.len() as u64);

		let Producers = ContainerCount::New(Closure.Producers.len() as u64);

		let Artifacts = ContainerCount::New(Closure.Artifacts.len() as u64);

		let Stages = ContainerCount::New(Closure.Stages.len() as u64);

		let Shards = ContainerCount::New(Closure.Shards.len() as u64);

		let Cross_Owner = ContainerCount::New(Closure.Cross_Owner.len() as u64);

		let Cross_Shard = ContainerCount::New(Closure.Cross_Shard.len() as u64);

		let Reasons = ContainerCount::New(Closure.Reasons.len() as u64);

		let Total = Owners
			+ Fact_Families
			+ Producers
			+ Artifacts
			+ Stages
			+ Shards
			+ Cross_Owner
			+ Cross_Shard;

		Struct {
			Mode: Closure.Mode.Label().to_string(),

			Full_Fallback: Closure.Full_Fallback,

			Owners,

			Fact_Families,

			Producers,

			Artifacts,

			Stages,

			Shards,

			Cross_Owner,

			Cross_Shard,

			Reasons,

			Total,
		}
	}
}

use Common::Notice::ContainerCount;
