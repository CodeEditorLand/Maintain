//! # StateAuthority::Model::Entry::RemovedSymbol::Struct: the RemovedSymbol row

/// One removed symbol checked absent from the status-bar installer.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Symbol: String,

	pub Absent: bool,
}
