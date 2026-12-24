//! # Derive::Editor::Extract::Type::TypeName: The projected type one TypeScript annotation names.
//!
//! ## Contract
//!
//! - `Fn`: The projected type one TypeScript annotation names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the shared contract.

use oxc_ast::ast;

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

use crate::Derive::Editor::Extract::Contract::Site::Enum as Site;

use crate::Derive::Editor::Extract::Type::TypeOf::Fn as TypeOf;

/// The projected type one TypeScript annotation names.
pub(crate) fn Fn(
	Annotated:Option<&ast::TSTypeAnnotation<'_>>,

	Selected:&str,

	Site:Site,

	Known:&[Type],
) -> String {
	let Annotated = M!(Take_Some_Or(Annotated, Each, return "Any".to_string()));

	TypeOf(&Annotated.type_annotation, Selected, Site, Known)
}
