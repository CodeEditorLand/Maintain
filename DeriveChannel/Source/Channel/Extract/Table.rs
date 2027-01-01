//! # DeriveChannel::Channel::Extract::Table: The invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Contract
//!
//! - `ExtractTable`: the invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

/// The invocation's grammar: `Variant => "wire",` repeated.
#[derive(Clone)]
pub struct ExtractTable {
	/// The pairs, in source order.
	pub Pair: Vec<(String, String)>,
}

#[path = "Table/ImplParse.rs"]
pub mod ImplParse;

// Canonical DeriveChannelExtractTable Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ExtractTableKind,
	"DeriveChannelExtractTable",
	ExtractTable,
	Columns = ["Pair"]
);

/// Canonical Container row for one ExtractTable.
pub type ExtractTableContainer = Carrier::Row<ExtractTableKind>;

impl ExtractTable {
	/// Wraps this ExtractTable row as one canonical Container row.
	pub fn As_Container(&self) -> ExtractTableContainer {
		ExtractTableContainer::From_Body(
			String::from("DeriveChannelExtractTable"),
			self.clone(),
		)
	}
}
