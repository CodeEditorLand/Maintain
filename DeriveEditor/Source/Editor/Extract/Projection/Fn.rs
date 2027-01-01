//! # DeriveEditor::Editor::Extract::Projection::Fn: Project one source module.
//!
//! ## Contract
//!
//! - `Fn`: Project one source module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Project one source module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or the selected class, enum or
/// service is absent, and when an enum has a computed member name or a
/// non-literal initialiser.
pub fn Fn(Request:&Request<'_>) -> Result<Projection, Vec<String>> {

	let Found = crate::Editor::Parse::Fn::Fn(
		Request.Text,

		Request.Path,

		Extractor { Known:Request.Known, Type:Request.Type },
	)?;

	Ok(Projection {
		Diagnostic:Found.Diagnostic,

		Generator:
			crate::Editor::Project::Contract::GeneratorIdentity::ContractGeneratorIdentity::Current(
			),

		Module:Found.Module,

		Schema:crate::Editor::Project::Contract::Schema::Const.to_string(),

		Source:SourceIdentity {
			Bytes:Request.Text.len(),

			Dependency:Vec::new(),

			Fingerprint:FingerprintFn(Request.Text),

			Language:"TypeScript".to_string(),

			Path:Request.Path.to_string(),

			Revision:Request.Revision.to_string(),
		},
	})
}

use crate::Editor::{
	Extract::{
		Contract::{
			Found::ContractFound as Found,
			Request::ContractRequestRow as Request,
		},
		Projection::Extractor::ProjectionExtractor as Extractor,
		Type::Fingerprint::Fn as FingerprintFn,
	},
	Parse,
	Project::{
		Contract::{
			Diagnostic::ContractDiagnostic as Diagnostic,
			Fingerprint::ContractFingerprint as Fingerprint,
			GeneratorIdentity::ContractGeneratorIdentity as GeneratorIdentity,
			Module::ContractModule as Module,
			Projection::ContractProjection as Projection,
			SourceIdentity::ContractSourceIdentity as SourceIdentity,
		},
		Model::Type::ProjectModelRow,
	},
};
