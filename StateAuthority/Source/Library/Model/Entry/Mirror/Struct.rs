//! # StateAuthority::Model::Entry::Mirror::Struct: the Mirror row

/// One mirror verdict (deleted, gated, pending or report-only).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Path: String,

	pub Symbol: String,

	pub Status: String,
}
