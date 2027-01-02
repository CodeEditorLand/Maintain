//! # StateAuthority::Model::Fact::CocoonOwnership::Struct: the CocoonOwnership row

/// Generated Cocoon MainThread ownership fact for one shape.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Source: String,

	pub Set: String,

	pub Methods: usize,

	pub MethodNames: Vec<String>,

	pub Present: bool,
}
