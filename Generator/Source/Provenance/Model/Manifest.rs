//! # Provenance::Model::Manifest: the computed provenance manifest

/// The computed provenance manifest (`Land.Provenance/1`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelManifest {
	/// Manifest schema tag.
	pub Schema: String,

	/// Digest algorithm (`sha256`).
	pub Digest: String,

	/// Producer that wrote this manifest.
	pub Generator: String,

	/// Shared derivation machine version (`land-derivation/1`).
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Machine: String,

	/// Authored ledger this manifest was computed from.
	pub Ledger: String,

	/// One entry per non-retired generator row, in ledger order.
	pub Generators: Vec<super::Entry::ModelEntryRow>,

	/// One entry per declared artifact family, in ledger order.
	pub Artifacts: Vec<super::Entry::ModelEntryRow>,
}
