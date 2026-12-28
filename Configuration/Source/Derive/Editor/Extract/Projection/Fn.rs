//! # Derive::Editor::Extract::Projection::Fn: Project one source module.
//!
//! ## Contract
//!
//! - `Fn`: Project one source module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Project one source module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or the selected class, enum or
/// service is absent, and when an enum has a computed member name or a
/// non-literal initialiser.
pub fn Fn(Request:&Request<'_>) -> Result<Projection, Vec<String>> {

	let Found = crate::Derive::Editor::Parse::Fn::Fn(
		Request.Text,

		Request.Path,

		Extractor { Known:Request.Known, Type:Request.Type },
	)?;

	Ok(Projection {
		Diagnostic:Found.Diagnostic,

		Generator:crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct::Current(),

		Module:Found.Module,

		Schema:crate::Derive::Editor::Project::Contract::Schema::Const.to_string(),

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

use crate::Derive::Editor::{
	Extract::{
		Contract::{Found::Struct as Found, Request::Struct as Request},
		Projection::Extractor::Struct as Extractor,
		Type::Fingerprint::Fn as FingerprintFn,
	},
	Lower,
	Parse,
	Project::{
		Contract::{
			Diagnostic::Struct as Diagnostic,
			Fingerprint::Struct as Fingerprint,
			GeneratorIdentity::Struct as GeneratorIdentity,
			Module::Struct as Module,
			Projection::Struct as Projection,
			SourceIdentity::Struct as SourceIdentity,
			Span::Struct as Span,
		},
		Expression::{
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
		},
		Model::{
			Field::Struct as Field,
			Operation::Struct as Operation,
			OperationKind::Enum as OperationKind,
			Parameter::Struct as Parameter,
			Service::Struct as Service,
			Type::Struct as Type,
			Variant::Struct as Variant,
		},
	},
};
