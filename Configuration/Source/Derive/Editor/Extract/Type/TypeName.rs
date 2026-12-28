//! # Derive::Editor::Extract::Type::TypeName: The projected type one TypeScript annotation names.
//!
//! ## Contract
//!
//! - `Fn`: The projected type one TypeScript annotation names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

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

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Extract::{Contract::Site::Enum as Site, Type::TypeOf::Fn as TypeOf},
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
