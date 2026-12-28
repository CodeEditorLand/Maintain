//! # Derive::Implementation::Record::Table::ReverseRow: One generated reverse route row.
//!
//! ## Contract
//!
//! - `Struct`: One generated reverse route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// One generated reverse route row.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The route key.
	pub(crate) Key:String,

	/// The route kind.
	pub(crate) Kind:String,

	/// The ext-host shape.
	pub(crate) Shape:String,

	/// The proxy method.
	pub(crate) Proxy:String,

	/// The ext-host shape family.
	pub(crate) Family:String,

	/// The handler id.
	#[serde(rename = "HandlerID")]
	pub(crate) HandlerID:String,

	/// The evidence source.
	pub(crate) Source:String,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Implementation::Record::Document::Source::Struct as Source;
