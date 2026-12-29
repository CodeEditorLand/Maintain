//! # Registry::Ledger::Row: one generator row in the generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: one generator row of the `Land.Generation/1` ledger.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Generators()` owns the source table.

/// One generator row of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	pub ID:String,

	/// Owning owner name.
	pub Owner:String,

	/// Provenance producer stamped on the generated output.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Generator version; bump when the emitted bytes can change.
	pub Version:String,

	/// Output schema or certificate tag owned by this generator.
	pub Schema:String,

	/// Independent freshness certificate path, or empty.
	pub Certificate:String,

	/// Exact command that regenerates every output of this generator.
	pub Regen:String,

	/// Commit policy: `CheckedIn`, `BuildOnly`, `Mixed` or `DirectiveOnly`.
	pub Policy:String,

	/// Explicit coverage policy: `Canonical`, `GateOnly` or `DirectiveOnly`.
	pub CertificatePolicy:String,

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
