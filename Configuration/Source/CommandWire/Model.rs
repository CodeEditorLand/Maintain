//! # CommandWire::Model: typed output of the command-wire derivation
//!
//! ## Contract
//!
//! - `Output` is the typed, serde-round-trippable result: the schema tag, the
//!   two derived tables (`ReactorCommands`, `ReactorDomainCommands`), the
//!   invariant check rows and the mirroring problem list.
//! - `WireRow` joins one descriptor row (`Channel`, canonical `Wire`) with the
//!   typed command-enum `Variant` that carries it.
//!
//! ## Limits
//!
//! - Pure data; no derivation or rendering logic lives here.

/// Stable schema tag of the typed command-wire output.
pub const Output_Schema: &str = "Land.CommandWire/1";

/// One derived wire row: the typed command variant, the Common channel variant
/// and the canonical wire string.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WireRow {
	/// Typed command-enum variant name (for example `ReadFile`).
	pub Variant: String,

	/// Common channel variant name (for example `FileReadFile`).
	pub Channel: String,

	/// Canonical wire string (`Common::IPC::Channel::Enum::AsStr`).
	pub Wire: String,

	/// Whether the typed command variant carries named fields
	/// (`Self::Variant { .. }` pattern) rather than being a unit variant.
	pub Has_Fields: bool,
}

/// One derived command table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Table {
	/// Table name (`ReactorCommands` or `ReactorDomainCommands`).
	pub Name: String,

	/// Number of derived rows.
	pub Row_Count: usize,

	/// Derived rows in canonical ascending wire order.
	pub Rows: Vec<WireRow>,
}

/// Typed output of the command-wire derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Schema tag (`Land.CommandWire/1`).
	pub Schema: String,

	/// Derived file table first, then the derived domain table.
	pub Tables: Vec<Table>,

	/// One check row per invariant; `Level` is `pass` or `error`.
	pub Checks: Vec<::Generator::Validate::CheckRow>,

	/// Every error row's message, in check order.
	pub Problems: Vec<String>,
}
