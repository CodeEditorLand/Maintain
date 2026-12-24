//! # Derive::Editor::Extract::Type::TypeOf: The projected name of one type expression.
//!
//! ## Contract
//!
//! - `Fn`: The projected name of one type expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the shared contract.

/// The projected name of one type expression.
///
/// Separate from `TypeName` so a container can recurse into its element: `T[]`
/// is a `Vec<T>`, and the element goes through exactly the same rules as a bare
/// `T` would.
pub(crate) fn Fn(
	Annotated:&ast::TSType<'_>,

	Selected:&str,

	Site:Site,

	Known:&[Type],
) -> String {
	match Annotated {
		ast::TSType::TSNumberKeyword(_) => {
			match Site {
				Site::Field | Site::Parameter => "U32".to_string(),

				Site::Return => "I32".to_string(),
			}
		},

		ast::TSType::TSBooleanKeyword(_) => "Boolean".to_string(),

		ast::TSType::TSStringKeyword(_) => "String".to_string(),

		ast::TSType::TSVoidKeyword(_) => "Unit".to_string(),

		ast::TSType::TSUnknownKeyword(_) => "Unknown".to_string(),

		ast::TSType::TSAnyKeyword(_) => "Any".to_string(),

		ast::TSType::TSNullKeyword(_) => "Null".to_string(),

		// An array is an ordered, growable sequence on both sides. The element
		// goes through the same rules, so `Position[]` becomes `Vec<Position>`
		// and `number[]` becomes `Vec<U32>`.
		ast::TSType::TSArrayType(Array) => {
			format!(
				"Vec<{}>",
				Fn(&Array.element_type, Selected, Site, Known)
			)
		},

		// A callback is a value, not a signature. `Box<dyn Fn(..) -> ..>` is
		// the representation that covers storing it in a field, returning it
		// and calling it later - all of which TypeScript allows - where a bare
		// `impl Fn` would reject them. The cost is one allocation, which is the
		// price of not narrowing the contract.
		ast::TSType::TSFunctionType(Function) => {
			let Argument:Vec<String> = Function
				.params
				.items
				.iter()
				.map(|Each| {
					TypeName(
						Each.type_annotation.as_deref(),
						Selected,
						Site::Parameter,
						Known,
					)
				})
				.collect();

			format!(
				"Fn~{}~{}",
				Argument.join(","),
				Fn(
					&Function.return_type.type_annotation,
					Selected,
					Site::Return,
					Known,
				)
			)
		},

		// `readonly T[]` restricts mutation; it does not name a different type.
		// The operator is dropped and the inner type decides, because what the
		// type *is* and what may be done to it are separate questions - and
		// only the first one is being answered here.
		ast::TSType::TSTypeOperatorType(Operator) => {
			Fn(&Operator.type_annotation, Selected, Site, Known)
		},

		ast::TSType::TSUnionType(Union) => Union_(Union, Selected, Known),

		ast::TSType::TSTypeReference(Reference) => {
			match &Reference.type_name {
				ast::TSTypeName::IdentifierReference(Identifier) => {
					Collapse(Identifier.name.as_str(), Selected, Known)
				},

				_ => "Unsupported".to_string(),
			}
		},

		_ => "Unsupported".to_string(),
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

use crate::Derive::Editor::Extract::Type::Union_::Fn as Union_;

use crate::Derive::Editor::Extract::Contract::Site::Enum as Site;

use crate::Derive::Editor::Extract::Type::TypeName::Fn as TypeName;
