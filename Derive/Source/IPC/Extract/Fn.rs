//! # Derive::IPC::Extract::Fn: Extract one operation from one module.
//!
//! ## Contract
//!
//! - `Fn`: Extract one operation from one module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// Extract one operation from one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the selected constant, class or
/// method is absent, or a parameter or return annotation is missing.
pub fn Fn(Request:&Request<'_>) -> Result<Operation, Vec<String>> {

	::DeriveEditor::Editor::Parse::Fn::Fn(
		Request.Text,

		Request.Path,

		Extractor {
			Class:Request.Class,
			Constant:Request.Constant,
			Method:Request.Method,
			Text:Request.Text,
		},
	)
}

use crate::IPC::Extract::{
	Constant::Fn as Constant,
	Extractor::ExtractExtractorRowType as Extractor,
	Request::ExtractRequestRow as Request,
};

use crate::IPC::Project::Operation::ProjectOperationRow as Operation;

use ::DeriveEditor::Editor::Parse;
