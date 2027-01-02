//! # StateAuthority::Model::Entry::DomMirror::Struct: the DomMirror row

/// One `sky://` channel and its `cel:*` DOM diagnostic mirror.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Channel: String,

	pub DomEvent: Option<String>,
}
