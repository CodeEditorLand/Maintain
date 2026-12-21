//! # Derive::Handler::Project::Handler: one IPC handler symbol
//!
//! ## Contract
//!
//! - `Struct`: one `pub async fn handle_*` symbol, its derived wire name and
//!   the repository-relative file it was declared in.
//! - `MUST` carry the file locator so a row can be traced to its declaration
//!   (mechanism: `File` field).
//!
//! ## Limits
//!
//! - Does not prove the router dispatches the wire name; the row records the
//!   symbol and the spelling-derived wire only.

use serde::{Deserialize, Serialize};

/// One Mountain IPC handler symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The Rust function name, including the `handle_` prefix.
	pub FunctionName:String,

	/// The wire name the router matches.
	pub WireName:String,

	/// The source file path relative to the Land root.
	pub File:String,
}
