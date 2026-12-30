//! # DeriveHandler::Handler::Project::Handler: one IPC handler symbol
//!
//! ## Contract
//!
//! - `Struct`: one handler export, its derived wire name and the
//!   repository-relative file it was declared in. A legacy `pub async fn
//!   handle_*` row carries its Rust function name and leaves `Module` empty; a
//!   Mountain ARRT export carries its Rust export name (`Fn`, `Route`,
//!   `Execute`, `Handle_*`) and its `::`-joined module path in `Module`.
//! - `MUST` carry the file locator so a row can be traced to its declaration
//!   (mechanism: `File` field).
//! - `MUST` keep `Module` additive and omit it when empty so a legacy row's
//!   JSON stays the same three keys (mechanism: `skip_serializing_if`).
//!
//! ## Limits
//!
//! - Does not prove the router dispatches the wire name; `Extract::Calls` and
//!   `Extract::Join` attach wires only when a dispatch arm names the module and
//!   export.

/// One Mountain IPC handler symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The Rust function name, including the `handle_` prefix.
	pub FunctionName:String,

	/// The wire name the router matches.
	pub WireName:String,

	/// The source file path relative to the Land root.
	pub File:String,

	/// The `::`-joined module path of an ARRT handler export; empty for a
	/// legacy `handle_*` symbol.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Module:String,
}

use serde::{Deserialize, Serialize};
