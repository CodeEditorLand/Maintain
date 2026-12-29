//! # Codegen::Generator::Services::Record::FactRef: one reference to a Rest fact row
//!
//! ## Contract
//!
//! - `Struct`: one reference to a Rest fact row: its table, ID, symbol, module,
//!   line and `SourceSHA256`.

/// One reference to a Rest fact row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {
	/// `services` or `schemas`.
	pub Table:String,

	/// The typed fact row ID in the `services` or `schemas` table of
	/// `Target/Knowledge.redb`.
	pub ID:String,

	/// The service symbol for a `services` row; empty for a schema row.
	pub Symbol:String,

	/// The tree-relative module that declares the row.
	pub Module:String,

	/// The declaration line, as recorded by Rest.
	pub Line:Option<u32>,

	/// The SHA-256 of the declaring file.
	#[serde(rename = "SourceSHA256")]
	pub SourceSHA256:String,
}
