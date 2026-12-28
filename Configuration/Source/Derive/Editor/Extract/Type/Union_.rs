//! # Derive::Editor::Extract::Type::Union_: A union of one carried type and `null`/`undefined` is an optional value.
//!
//! ## Contract
//!
//! - `Fn`: A union of one carried type and `null`/`undefined` is an optional
//!   value.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

/// A union of one carried type and `null`/`undefined` is an optional value.
///
/// Any other union - two records, a string literal set, an intersection - is
/// outside the vocabulary and refuses rather than becoming a guess.
pub(crate) fn Fn(
	Union:&ast::TSUnionType<'_>,

	Selected:&str,

	Known:&[Type],
) -> String {

	let mut Inner:Option<&ast::TSType<'_>> = None;

	let mut Absent = false;

	for Each in Union.types.iter() {
		match Each {
			ast::TSType::TSNullKeyword(_)

			| ast::TSType::TSUndefinedKeyword(_) => Absent = true,

			Other => {
				if Inner.is_some() {
					return "Unsupported".to_string();
				}

				Inner = Some(Other);
			},
		}
	}

	let Inner = match Inner {
		Some(ast::TSType::TSTypeReference(Reference)) => {
			match &Reference.type_name {
				ast::TSTypeName::IdentifierReference(Identifier) => {
					Collapse(Identifier.name.as_str(), Selected, Known)
				},

				_ => return "Unsupported".to_string(),
			}
		},

		_ => return "Unsupported".to_string(),
	};

	match Absent {
		true => format!("Option:{Inner}"),

		false => "Unsupported".to_string(),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Extract::Type::Collapse::Fn as Collapse,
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
