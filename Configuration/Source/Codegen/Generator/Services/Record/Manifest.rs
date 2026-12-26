//! # Codegen::Generator::Services::Record::Manifest: the authored Services manifest
//!
//! ## Contract
//!
//! - `Struct`: the authored `Element/Sky/Model/Services.json` row set: the
//!   header, the `__CEL_SERVICES__` declaration, and one `Row` per
//!   `Services.d.ts` interface, bag key or derived shape.

/// The authored Services manifest.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {

	/// The manifest schema tag.
	pub Schema:String,

	/// The tree-relative generated file this manifest renders.
	pub Source:String,

	/// The leading comment block of `Services.d.ts`.
	pub Header:String,

	/// The `__CEL_SERVICES__` declaration line.
	pub Declare:String,

	/// The interface after which the declaration is emitted.
	pub DeclareAfter:String,

	/// The interface rows, in source order.
	pub Interfaces:Vec<Row>,
}

use super::Row::Struct as Row;
