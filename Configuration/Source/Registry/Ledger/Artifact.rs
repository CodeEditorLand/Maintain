//! # Registry::Ledger::Artifact: one declared artifact family in the generation-ledger view
//!
//! ## Contract
//!
//! - `LedgerArtifactRow`: one declared generated-artifact family of the
//!   `Land.Generation/1` ledger that is not discovered from a generator scan.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Derivations()`/`Other_Artifacts()` own the
//!   source tables.

/// One declared generated-artifact family of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerArtifactRow {

	/// Stable artifact-family id (`<Domain>.<Surface>.<Name>`).
	pub ID:String,

	/// Owning domain label (`Maintain`, `Store`, `Rest`, `Common`,
	/// `Mountain`).
	pub Domain:String,

	/// Provenance producer named by the artifact's banner and certificate.
	pub Producer:String,

	/// Generator source relative to the Land root.
	pub Source:String,

	/// Generator version; bump when the emitted bytes can change.
	pub Version:String,

	/// Output schema or certificate tag owned by this artifact family.
	pub Schema:String,

	/// Independent freshness certificate path, or empty when none exists.
	pub Certificate:String,

	/// Source-of-truth inputs: repository-relative files, directories or
	/// globs.
	pub Inputs:Vec<String>,

	/// Generated outputs: a path, a directory or a `path#Section` slice.
	pub Outputs:Vec<String>,

	/// Exact command that regenerates every output of this family.
	pub Regen:String,

	/// Commit policy: `CheckedIn`, `BuildOnly`, `Mixed` or `DirectiveOnly`.
	pub Policy:String,

	/// Explicit coverage policy: `Canonical`, `GateOnly` or `DirectiveOnly`.
	pub CertificatePolicy:String,

	/// Gate or validator that owns this family's semantic freshness.
	pub Gate:String,

	/// Every renderer or helper source file of this artifact family.
	pub Renderers:Vec<String>,

	/// Canonical emission mechanism of this artifact family.
	pub Mechanism:String,

	/// Emitted source language of this artifact family.
	pub Language:String,
}

/// Validates one declared artifact-family row: ID and Domain are required.
pub fn Validate_Artifact(Body:&LedgerArtifactRow) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Domain.trim().is_empty() {
		return Err(format!(
			"ledger artifact `{}`: ID and Domain are required",

			Body.ID
		));
	}

	Ok(())
}

// Canonical ledger-artifact Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerArtifactKind,

	"LedgerArtifact",

	LedgerArtifactRow,

	Columns = [
		"ID",

		"Domain",

		"Producer",

		"Source",

		"Version",

		"Schema",

		"Certificate",

		"Inputs",

		"Outputs",

		"Regen",

		"Policy",

		"CertificatePolicy",

		"Gate",

		"Renderers",

		"Mechanism",

		"Language",
	],

	Validate = Validate_Artifact
);

/// Canonical Container row for one declared artifact family.
pub type ArtifactRow = Common::Notice::Row<LedgerArtifactKind>;

impl LedgerArtifactRow {

	/// Wraps this artifact body as one canonical Container row.
	pub fn As_Container(&self) -> ArtifactRow {
		ArtifactRow::From_Body(format!("Artifact/{}", self.ID), self.clone())
	}
}
