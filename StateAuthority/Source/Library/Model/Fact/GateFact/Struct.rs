//! # StateAuthority::Model::Fact::GateFact::Struct: the GateFact row

/// One derived Sky gate constant (`const <Symbol> = <Expression>;`).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Symbol: String,

	pub Expression: Option<String>,

	pub Present: bool,

	pub NativeRPC: bool,
}
