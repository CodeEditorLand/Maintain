//! # DeriveTransport::Transport::Project::Classified: One source row that is not a manifest row.
//!
//! ## Contract
//!
//! - `Struct`: one source row that is not a manifest row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project`; the parent module owns the
//!   shared contract.

/// One source row that is not a manifest row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The source table that owns the row.
	pub Source:String,

	/// The source row identifier.
	pub ID:String,

	/// Why the row is not a manifest row.
	pub Reason:String,
}
