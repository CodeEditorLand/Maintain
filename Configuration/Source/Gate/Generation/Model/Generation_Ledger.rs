//! # Gate::Generation::Model::Generation_Ledger: The generation ledger document.
//!
//! ## Contract
//!
//! - `Struct`: The generation ledger document.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Model`; the parent module owns the shared
//!   contract.

/// The generation ledger document.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Ledger schema (`Land.Generation/1`).
	pub Schema:String,

	/// The owner rows.
	pub Owners:Vec<crate::Gate::Generation::Model::Generation_Owner::Struct>,

	/// The generator rows.
	pub Generators:Vec<crate::Gate::Generation::Model::Generation_Row::Struct>,

	/// Declared artifact families that are not discovered from a generator
	/// scan (Rust-owned tools, derivation outputs and reflected facts).
	#[serde(default)]
	pub Artifacts:
		Vec<crate::Gate::Generation::Model::Generation_Artifact::Struct>,

	/// Report-mode overlap findings.
	#[serde(default)]
	pub Findings:
		Vec<crate::Gate::Generation::Model::Generation_Finding::Struct>,

	/// Output paths whose duplicate producer is allowlisted in report mode.
	#[serde(default)]
	pub Overlaps:Vec<String>,

	/// Sources whose splice calls are allowlisted; every current splicing
	/// source is listed explicitly and must name a registered generator
	/// source.
	#[serde(default)]
	pub SpliceAllow:Vec<String>,
}

use serde::Deserialize;
