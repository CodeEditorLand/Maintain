//! # Derive::Editor::Extract::Type::Union_: A union of one carried type and `null`/`undefined` is an optional value.
//!
//! ## Contract
//!
//! - `Fn`: A union of one carried type and `null`/`undefined` is an optional value.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the shared contract.

/// A union of one carried type and `null`/`undefined` is an optional value.
///
/// Any other union - two records, a string literal set, an intersection - is
/// outside the vocabulary and refuses rather than becoming a guess.
pub(crate) fn Fn(Union:&ast::TSUnionType<'_>, Selected:&str, Known:&[Type]) -> String {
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

use crate::Derive::Editor::Extract::Type::Collapse::Fn as Collapse;
