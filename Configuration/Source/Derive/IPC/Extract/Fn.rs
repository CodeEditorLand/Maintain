//! # Derive::IPC::Extract::Fn: Extract one operation from one module.
//!
//! ## Contract
//!
//! - `Fn`: Extract one operation from one module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared contract.

use crate::Derive::Editor::Parse;

use crate::Derive::IPC::Project::Cancellation::Struct as Cancellation;
use crate::Derive::IPC::Project::Operation::Struct as Operation;
use crate::Derive::IPC::Project::Outcome::Struct as Outcome;
use crate::Derive::IPC::Project::Parameter::Struct as Parameter;
use crate::Derive::IPC::Project::Schema::Const as Schema;

use crate::Derive::IPC::Extract::Request::Struct as Request;

use crate::Derive::IPC::Extract::Extractor::Struct as Extractor;

use crate::Derive::IPC::Extract::Constant::Fn as Constant;

/// Extract one operation from one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the selected constant, class or
/// method is absent, or a parameter or return annotation is missing.
pub fn Fn(Request:&Request<'_>) -> Result<Operation, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(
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
