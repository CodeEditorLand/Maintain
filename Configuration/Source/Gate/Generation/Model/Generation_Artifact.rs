//! # Gate::Generation::Model::Generation_Artifact: One declared generated-artifact family in `Element/Maintain/Model/Generation.json`.
//!
//! ## Contract
//!
//! - `Struct`: One declared generated-artifact family that is not discovered
//!   from the Codegen/Mountain/Water/Exchange generator scans (for example
//!   `Maintain.Derive.FactKeys`, `Maintain.KnowledgeDCE`, `Maintain.Template`,
//!   `Maintain.Tools.TauriSurface`, `Rest.Fact.TauriConfig`).
//! - `MUST` carry the same provenance columns as a generator row: `Version`,
//!   `Schema`, `Certificate`, `Regen` and `Policy`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Model`; the parent module owns the shared
//!   contract.

/// One declared generated-artifact family in `Generation.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Stable artifact-family id (`<Domain>.<Surface>.<Name>`).
	pub ID:String,

	/// Owning domain label (`Maintain`, `Rest`, `Water`, ...).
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
	#[serde(default)]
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
	#[serde(default)]
	pub CertificatePolicy:String,

	/// Gate or validator that owns this family's semantic freshness.
	#[serde(default)]
	pub Gate:String,
}

use serde::Deserialize;
