//! # Gate::Generation::Discover::Generation_Discovered: One discovered generator: the id, producer and source the tree declares.
//!
//! ## Contract
//!
//! - `DiscoverGeneration_Discovered`: One discovered generator, derivation
//!   artifact family or Element build script: the id, producer, source and
//!   ledger kind the tree declares.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

/// One discovered emitter: the id, producer, source and ledger kind the tree
/// declares.
pub struct DiscoverGeneration_Discovered {
	/// Stable generator id.
	pub ID: String,

	/// Provenance producer.
	pub Producer: String,

	/// Generator source relative to the Land root.
	pub Source: String,

	/// Which ledger section this discovered emitter belongs to.
	pub Kind: super::Discover_Generation_Kind::Discover_Generation_Kind,
}
