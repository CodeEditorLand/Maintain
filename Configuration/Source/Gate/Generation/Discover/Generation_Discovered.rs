//! # Gate::Generation::Discover::Generation_Discovered: One discovered generator: the id, producer and source the tree declares.
//!
//! ## Contract
//!
//! - `Struct`: One discovered generator: the id, producer and source the tree declares.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the shared contract.

/// One discovered generator: the id, producer and source the tree declares.
pub struct Struct {
	/// Stable generator id.
	pub(super) ID:String,

	/// Provenance producer.
	pub(super) Producer:String,

	/// Generator source relative to the Land root.
	pub(super) Source:String,
}
