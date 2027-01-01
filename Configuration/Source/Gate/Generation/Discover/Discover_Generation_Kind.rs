//! # Gate::Generation::Discover::Discover_Generation_Kind: Which ledger section a discovered emitter belongs to.
//!
//! ## Contract
//!
//! - `Enum`: `Generator` (a discovered generator row), `Artifact` (a declared
//!   derivation or extra artifact family) or `Build_Script` (a Cargo build
//!   script declared by an Element manifest).
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the shared
//!   contract.

/// Which ledger section a discovered emitter belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discover_Generation_Kind {

	Generator,

	Artifact,

	Build_Script,
}
