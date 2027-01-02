//! # StateAuthority::Model::Report::DerivedFrom::Struct: the DerivedFrom row

/// Source paths the matrix is derived from.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub UpstreamServices: String,

	pub CocoonOwnershipPolicy: String,

	pub SkyBridgeDirectory: String,
}
