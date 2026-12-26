//! # Gate::Generation::Model::Generation_Row: One generator row in `Element/Maintain/Model/Generation.json`.
//!
//! ## Contract
//!
//! - `Struct`: One generator row in `Element/Maintain/Model/Generation.json`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Model`; the parent module owns the shared
//!   contract.

/// One generator row in `Element/Maintain/Model/Generation.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	pub ID:String,

	/// Owning owner name.
	pub Owner:String,

	/// Provenance producer stamped on the generated output.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Migration status: `Registered`, `Migrated`, `Legacy` or `Retired`.
	pub Status:String,

	/// The typed model the generator consumes.
	pub Model:String,

	/// The generator inputs.
	pub Inputs:Vec<String>,

	/// The generated outputs: a path or a `path#Section` slice.
	pub Outputs:Vec<String>,

	/// Renderer kind: `tsrs`, `Template`, `Quote`, `Serde`, `JSON` or `Raw`.
	pub Renderer:String,

	/// The generator's write effect.
	pub Effect:String,

	/// The gate that checks this generator's output.
	pub Gate:String,
}

use serde::Deserialize;
