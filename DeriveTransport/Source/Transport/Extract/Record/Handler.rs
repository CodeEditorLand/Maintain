//! # DeriveTransport::Transport::Extract::Record::Handler: One HandlerRegistry row.
//!
//! ## Contract
//!
//! - `RecordHandlerRow`: one HandlerRegistry row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Record`; the parent
//!   module owns the shared contract.

/// One HandlerRegistry row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordHandlerRow {
	/// The handler function name (`Route` or `Fn`).
	pub FunctionName: String,

	/// The wire the handler is registered under.
	pub WireName: String,

	/// The handler source file.
	pub File: String,

	/// The handler module path.
	pub Module: String,
}
