//! # Registry::Ledger::Row: one generator row in the generation-ledger view
//!
//! ## Contract
//!
//! - `LedgerRowRow`: one generator row of the `Land.Generation/1` ledger.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Generators()` owns the source table.

/// One generator row of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerRowRow {
	/// Stable generator id (`<Owner>.<Surface>.<Name>`).
	pub ID: String,

	/// Owning owner name.
	pub Owner: String,

	/// Provenance producer stamped on the generated output.
	pub Producer: String,

	/// Generator source relative to the Land root.
	pub Source: String,

	/// Generator version; bump when the emitted bytes can change.
	pub Version: String,

	/// Output schema or certificate tag owned by this generator.
	pub Schema: String,

	/// Independent freshness certificate path, or empty.
	pub Certificate: String,

	/// Exact command that regenerates every output of this generator.
	pub Regen: String,

	/// Commit policy: `CheckedIn`, `BuildOnly`, `Mixed` or `DirectiveOnly`.
	pub Policy: String,

	/// Explicit coverage policy: `Canonical`, `GateOnly` or `DirectiveOnly`.
	pub CertificatePolicy: String,

	/// Migration status: `Registered`, `Migrated`, `Legacy` or `Retired`.
	pub Status: String,

	/// The typed model the generator consumes.
	pub Model: String,

	/// The generator inputs.
	pub Inputs: Vec<String>,

	/// The generated outputs: a path or a `path#Section` slice.
	pub Outputs: Vec<String>,

	/// Renderer kind: `tsrs`, `Template`, `Quote`, `Serde`, `JSON` or `Raw`.
	pub Renderer: String,

	/// The generator's write effect.
	pub Effect: String,

	/// The gate that checks this generator's output.
	pub Gate: String,

	/// Every renderer or helper source file of this generator.
	pub Renderers: Vec<String>,

	/// Canonical emission mechanism of this generator.
	pub Mechanism: String,

	/// Emitted source language of this generator.
	pub Language: String,
}

/// Validates one ledger generator row: ID and Owner are required.
pub fn Validate_Generator(Body: &LedgerRowRow) -> Result<(), String> {
	if Body.ID.trim().is_empty() || Body.Owner.trim().is_empty() {
		return Err(format!(
			"ledger generator `{}`: ID and Owner are required",
			Body.ID
		));
	}

	Ok(())
}

// Canonical ledger-generator Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerGeneratorKind,
	"LedgerGenerator",
	LedgerRowRow,
	Columns = [
		"ID",
		"Owner",
		"Producer",
		"Source",
		"Version",
		"Schema",
		"Certificate",
		"Regen",
		"Policy",
		"CertificatePolicy",
		"Status",
		"Model",
		"Inputs",
		"Outputs",
		"Renderer",
		"Effect",
		"Gate",
		"Renderers",
		"Mechanism",
		"Language"
	],
	Validate = Validate_Generator
);

/// Canonical Container row for one ledger generator.
pub type GeneratorRow = Common::Notice::Row<LedgerGeneratorKind>;

impl LedgerRowRow {
	/// Wraps this generator body as one canonical Container row.
	pub fn As_Container(&self) -> GeneratorRow {
		GeneratorRow::From_Body(format!("Generator/{}", self.ID), self.clone())
	}
}
