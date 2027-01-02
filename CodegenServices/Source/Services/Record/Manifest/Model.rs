//! # CodegenServices::Services::Record::Manifest::Model: the authored Services manifest row set
//!
//! ## Contract
//!
//! - `Struct`: the authored Services manifest row set: the header, the
//!   `__CEL_SERVICES__` declaration, and one `Row` per `Services.d.ts`
//!   interface, bag key or derived shape.
//! - `Kind` and `Type`: the canonical `CodegenServicesRecordManifest` Container
//!   kind (`Body = Struct`) and row alias; `As_Container` wraps one manifest
//!   row as a canonical Container row.
//!
//! ## Limits
//!
//! - The manifest is authored source, not a derivation: only its fact
//!   references are checked against the fact tree; the TypeScript member text
//!   and derived shapes stay authored here.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

/// The authored Services manifest.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {
	/// The manifest schema tag.
	pub Schema: String,

	/// The tree-relative generated file this manifest renders.
	pub Source: String,

	/// The leading comment block of `Services.d.ts`.
	pub Header: String,

	/// The `__CEL_SERVICES__` declaration line.
	pub Declare: String,

	/// The interface after which the declaration is emitted.
	pub DeclareAfter: String,

	/// The interface rows, in source order.
	pub Interfaces: Vec<Row>,
}

// Canonical CodegenServicesRecordManifest Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	Kind,
	"CodegenServicesRecordManifest",
	Struct,
	Columns =
		["Schema", "Source", "Header", "Declare", "DeclareAfter", "Interfaces"],
	Validate = super::Validate::Fn
);

/// Canonical Container row for one Services manifest.
pub type Type = Carrier::Row<Kind>;

use crate::Services::Record::Row::RecordRowRow as Row;
