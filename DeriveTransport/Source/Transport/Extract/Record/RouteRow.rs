//! # DeriveTransport::Transport::Extract::Record::RouteRow: One Common Domain Route row.
//!
//! ## Contract
//!
//! - `RecordRouteRow`: one Common Domain Route preset, profile or overlay row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Record`; the parent
//!   module owns the shared contract.

/// One Common Domain Route row.
#[derive(Debug, Clone)]
pub struct RecordRouteRow {
	/// The stable row id.
	pub ID: String,

	/// `Preset`, `Profile` or `Overlay`.
	pub Kind: String,

	/// The transport dimension value.
	pub Transport: String,

	/// The route/preset name.
	pub Route: String,
}
