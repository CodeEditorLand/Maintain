//! # DeriveHandler::Handler::Project::Call: one dispatch arm call to a handler
//!
//! ## Contract
//!
//! - `Struct`: one wire a dispatch table arm answers, the module path of the
//!   handler it calls, the export name that module answers with, and the
//!   repository-relative file the arm was read from.
//! - `MUST` keep `Wire` as the exact wire string the arm pattern or guard
//!   states; a prefix guard yields no call (mechanism: the `Extract::Calls`
//!   pattern reader).
//! - `MUST` keep `Module` and `Function` as the resolved call target, never a
//!   guess from the arm text (mechanism: the alias table the reader builds).
//!
//! ## Limits
//!
//! - Does not prove the handler module exports `Function`; `Extract::Join`
//!   joins the call against the extracted exports and an unmatched call yields
//!   no handler row.
//! - Does not resolve a call whose callee is a local function, a closure or a
//!   macro argument that is not an identifier bound to a module.

/// One dispatch arm call to a handler export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The wire string the arm pattern or guard names.
	pub Wire:String,

	/// The handler module path, `::`-joined (`Terminal::TerminalCreate`).
	pub Module:String,

	/// The export function name the module answers with (`Fn`, `Route`, ...).
	pub Function:String,

	/// The source file path relative to the Land root.
	pub File:String,
}

use serde::{Deserialize, Serialize};
