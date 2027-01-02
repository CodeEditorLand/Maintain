//! # StateAuthority::Model::Fact::ServiceUpstream::Struct: the ServiceUpstream row

/// Upstream VS Code service fact carried by the typed Services manifest.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Table: String,

	pub ID: String,

	pub Symbol: String,

	pub Module: String,

	pub Line: u64,

	pub SourceSHA256: String,
}
