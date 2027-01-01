//! # Documentation::Render::Plan: one tree's cache decision before scheduling
//!
//! ## Contract
//!
//! - `Enum::Current(Outcome)`: the tree's content address matched and its
//!   recorded doc tree is current, so the builder is not scheduled.
//! - `Enum::Affected { Identity, Cache, Why, Input_Digest }`: the tree needs
//!   its builder scheduled on a bounded lane.
//!
//! ## Limits
//!
//! - Holds only the decision; probing and recording belong to `Step`.

/// One tree's cache decision before scheduling.
#[derive(Clone)]
pub enum Enum {
	/// The tree is current and reused without building.
	Current(crate::Documentation::Render::Outcome::Struct),

	/// The tree needs its builder scheduled.
	Affected {
		/// The tree's content address.
		Identity: Hosted::Stage::Cache::Identity,

		/// Cache outcome of the probe.
		Cache: Hosted::Stage::Cache_Status,

		/// Why the tree needs rebuilding.
		Why: Hosted::Stage::Why_Rebuilt,

		/// SHA-256 of the tree's input digest.
		Input_Digest: String,
	},
}
