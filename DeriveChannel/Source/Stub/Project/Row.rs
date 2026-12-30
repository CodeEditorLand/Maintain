//! # DeriveChannel::Stub::Project::Row: one declared channel stub
//!
//! ## Contract
//!
//! - `Struct`: one `(Channel, Methods)` row, in declaration order; `Methods` is
//!   the raw JSON text the table declares.
//! - `MUST` keep `Methods` as the source's own text, not a parsed value
//!   (mechanism: `String` field).
//!
//! ## Limits
//!
//! - Does not parse `Methods`; the row may carry the `__Stub` sentinels
//!   verbatim and the consumer's hydrator owns them.

/// One declared channel stub row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The channel id the row stubs.
	pub Channel:String,

	/// The declared methods JSON, as the table's raw string spells it.
	pub Methods:String,
}

use serde::{Deserialize, Serialize};
