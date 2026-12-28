//! # Query::Demand::Contract::Demand: one named question

/// One named question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The demand family; this pilot answers `Type.Resolve`.
	pub Family:String,

	/// The upstream source name; this pilot answers `VSCode`.
	pub Source:String,

	/// The tree locator of the source file, under `src/`.
	pub Scope:String,

	/// The type name to lower.
	pub Type:String,

	/// The projection representation; this pilot answers
	/// `Project::Contract::Schema::Const`.
	pub Representation:String,

	/// Member names that must be lowered in the type.
	pub Required:Vec<String>,
}

use serde::Deserialize;
