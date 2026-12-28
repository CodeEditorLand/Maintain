//! # Derive::Editor::Extract::Type::TypeOf: The projected name of one type expression.
//!
//! ## Contract
//!
//! - `Fn`: The projected name of one type expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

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
			format!("Vec<{}>", Fn(&Array.element_type, Selected, Site, Known))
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

				// A one-level qualified type name (`ns.Member`) is the member
				// the namespace import exposes; the import closure resolves
				// that member to its exported type under the member's name.
				ast::TSTypeName::QualifiedName(Inner) => {
					match &Inner.left {
						ast::TSTypeName::IdentifierReference(_) => {
							Collapse(Inner.right.name.as_str(), Selected, Known)
						},

						_ => "Unsupported".to_string(),
					}
				},

				_ => "Unsupported".to_string(),
			}
		},

		_ => "Unsupported".to_string(),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Extract::{
		Contract::Site::Enum as Site,
		Type::{
			Collapse::Fn as Collapse,
			TypeName::Fn as TypeName,
			Union_::Fn as Union_,
		},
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
