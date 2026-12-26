//! # Codegen::Generator::Services::Record::Member: one member of an interface row
//!
//! ## Contract
//!
//! - `Struct`: one member of an interface row: its exact TypeScript member text
//!   and its upstream schema member name, when one exists.

/// One member of an interface row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {

	/// The exact TypeScript member text, including its leading doc comment.
	pub TS:String,

	/// The upstream schema member name, or null when the schema has no row.
	pub FactMember:Option<String>,
}
