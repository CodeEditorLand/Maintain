//! # Gate::Generation::Discover::Generation_Discovered: One discovered generator: the id, producer and source the tree declares.
//!
//! ## Contract
//!
//! - `Struct`: One discovered generator: the id, producer and source the tree
//!   declares.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

/// One discovered generator: the id, producer and source the tree declares.
pub struct DiscoverGeneration_Discovered {
	/// Stable generator id.
	pub ID:String,

	/// Provenance producer.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Which ledger section this discovered emitter belongs to.
	pub Kind:super::Discover_Generation_Kind::Discover_Generation_Kind,
}
