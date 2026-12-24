//! # Derive::Implementation::Record::Table::ReverseRow: One generated reverse route row.
//!
//! ## Contract
//!
//! - `Struct`: One generated reverse route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

use crate::Derive::Implementation::Record::Document::Source::Struct as Source;

/// One generated reverse route row.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The route key.
	Key:String,

	/// The route kind.
	Kind:String,

	/// The ext-host shape.
	Shape:String,

	/// The proxy method.
	Proxy:String,

	/// The handler id.
	HandlerId:String,

	/// The evidence source.
	Source:String,
}
