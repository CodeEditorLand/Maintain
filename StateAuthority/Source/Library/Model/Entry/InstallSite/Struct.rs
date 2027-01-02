//! # StateAuthority::Model::Entry::InstallSite::Struct: the InstallSite row

/// One wildcard language-provider install site and its gate state.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Path: String,

	pub Symbol: String,

	pub NativeGatePresent: bool,
}
