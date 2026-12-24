//! # Derive::Editor::Extract::Projection::Fn: Project one source module.
//!
//! ## Contract
//!
//! - `Fn`: Project one source module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

use crate::Derive::Editor::Lower;
use crate::Derive::Editor::Parse;
use crate::Derive::Editor::Project::Contract::Diagnostic::Struct as Diagnostic;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Model::Field::Struct as Field;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct as GeneratorIdentity;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::Module::Struct as Module;
use crate::Derive::Editor::Project::Model::Operation::Struct as Operation;
use crate::Derive::Editor::Project::Model::OperationKind::Enum as OperationKind;
use crate::Derive::Editor::Project::Model::Parameter::Struct as Parameter;
use crate::Derive::Editor::Project::Contract::Projection::Struct as Projection;
use crate::Derive::Editor::Project::Model::Service::Struct as Service;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Editor::Project::Model::Variant::Struct as Variant;

use crate::Derive::Editor::Extract::Contract::Request::Struct as Request;

use crate::Derive::Editor::Extract::Contract::Found::Struct as Found;

use crate::Derive::Editor::Extract::Projection::Extractor::Struct as Extractor;

use crate::Derive::Editor::Extract::Type::Fingerprint::Fn as FingerprintFn;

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
