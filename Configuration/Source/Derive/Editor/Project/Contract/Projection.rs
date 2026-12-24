//! # Derive::Editor::Project::Contract::Projection: One selected source module, projected.
//!
//! ## Contract
//!
//! - `Struct`: One selected source module, projected.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Contract`; the parent module owns the shared contract.

/// One selected source module, projected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The schema this projection was written as.
	pub Schema:String,

	/// Which source produced it, and the fingerprint that proves it.
	pub Source:SourceIdentity,

	/// The selected types and their operations.
	pub Module:Module,

	/// What the producer could and could not do.
	pub Diagnostic:Diagnostic,

	/// What produced this projection.
	///
	/// Without this the plan records what it was derived from but not what
	/// derived it, so a change to a lowering rule invalidates every downstream
	/// artifact with nothing in the plan to explain why. `Deterministic-
	/// Computation` rule 4 requires the implementation to be identified
	/// separately from its input; this is that identity.
	#[serde(default)]
	pub Generator:GeneratorIdentity,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Editor::Project::Contract::Schema::Const as Schema;

use crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct as GeneratorIdentity;

use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;

use crate::Derive::Editor::Project::Contract::Module::Struct as Module;

use crate::Derive::Editor::Project::Contract::Diagnostic::Struct as Diagnostic;
