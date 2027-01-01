//! # Provenance::Model::Entry: one generator or artifact family's recorded provenance

/// One generator or artifact family's recorded provenance.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelEntryRow {
	/// Ledger row id.
	pub ID: String,

	/// Producer named by the output banner.
	pub Producer: String,

	/// Generator version copied from the ledger.
	pub Version: String,

	/// Output schema or certificate tag copied from the ledger.
	pub Schema: String,

	/// Canonical certificate machine version, when the row's certificate is
	/// `Land.Certificate/1`.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Machine: String,

	/// Canonical certificate derivation domain, when available.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Domain: String,

	/// Canonical certificate base input key, when available.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Input: String,

	/// Canonical certificate final key, when available.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Key: String,

	/// Independent certificate path, or empty.
	#[serde(default)]
	pub Certificate: String,

	/// Exact regeneration command copied from the ledger.
	pub Regen: String,

	/// Commit policy copied from the ledger.
	pub Policy: String,

	/// Recorded source-of-truth inputs.
	pub Inputs: Vec<super::Digest_Row::ModelDigest_RowRow>,

	/// Recorded generated outputs.
	pub Outputs: Vec<super::Digest_Row::ModelDigest_RowRow>,
}
