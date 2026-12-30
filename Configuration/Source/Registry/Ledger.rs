//! # Registry::Ledger: the owned in-memory generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: the `Land.Generation/1` ledger shape (`Schema`, `Owners`,
//!   `Generators`, `Artifacts`, `Findings`, `Overlaps`, `SpliceAllow`).
//! - `Fn()`: builds the view by decoding `Registry::Projection::Rows()` through
//!   `Registry::Projection::From_Rows`, so the in-memory ledger and the
//!   published `DerivedGenerationRegistry` rows share one projection path. No
//!   file read and no serde round-trip.
//!
//! ## Limits
//!
//! - A read-only in-memory view; the typed tables stay the single owner and
//!   `Registry::Projection` publishes the derived rows for cross-Element
//!   consumers.

pub mod Owner;

pub mod Row;

pub mod Artifact;

pub mod Finding;

/// The generation ledger view built from the typed registry tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Ledger schema (`Land.Generation/1`).
	pub Schema:String,

	/// The owner rows.
	pub Owners:Vec<Owner::Struct>,

	/// The generator rows.
	pub Generators:Vec<Row::Struct>,

	/// Declared artifact families that are not discovered from a generator
	/// scan.
	pub Artifacts:Vec<Artifact::Struct>,

	/// Report-mode overlap findings.
	pub Findings:Vec<Finding::Struct>,

	/// Output paths whose duplicate producer is allowlisted in report mode.
	pub Overlaps:Vec<String>,

	/// Sources whose splice calls are allowlisted.
	pub SpliceAllow:Vec<String>,
}

/// Build the generation-ledger view from the typed registry tables.
pub fn Fn() -> Struct {
	super::Projection::From_Rows(&super::Projection::Rows())
}
