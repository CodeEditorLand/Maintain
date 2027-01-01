//! # DeriveHandler::Handler::Project::Call: one dispatch arm call to a handler
//!
//! ## Contract
//!
//! - `ProjectCall`: one wire a dispatch table arm answers, the module path of
//!   the handler it calls, the export name that module answers with, and the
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
pub struct ProjectCall {
	/// The wire string the arm pattern or guard names.
	pub Wire: String,

	/// The handler module path, `::`-joined (`Terminal::TerminalCreate`).
	pub Module: String,

	/// The export function name the module answers with (`Fn`, `Route`, ...).
	pub Function: String,

	/// The source file path relative to the Land root.
	pub File: String,
}

/// Validates one ProjectCall row: File is required.
pub fn Validate_ProjectCall(Body: &ProjectCall) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from("DeriveHandlerProjectCall: File is required"));
	}

	Ok(())
}

// Canonical DeriveHandlerProjectCall Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectCallKind,
	"DeriveHandlerProjectCall",
	ProjectCall,
	Columns = ["Wire", "Module", "Function", "File"],
	Validate = Validate_ProjectCall
);

/// Canonical Container row for one ProjectCall.
pub type ProjectCallContainer = Carrier::Row<ProjectCallKind>;

impl ProjectCall {
	/// Wraps this ProjectCall row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectCallContainer {
		ProjectCallContainer::From_Body(
			format!("DeriveHandlerProjectCall:{}", self.File),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
