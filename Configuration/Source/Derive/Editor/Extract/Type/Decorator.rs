//! # Derive::Editor::Extract::Type::Decorator: The service one exported binding declares, when it declares one.
//!
//! ## Contract
//!
//! - `Fn`: The service one exported binding declares, when it declares one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

/// The service one exported binding declares, when it declares one.
///
/// `export const ICommandService =
/// createDecorator<ICommandService>('commandService')` is three facts at once:
/// a name, a contract and an identity. All three are kept, because the identity
/// is the value the dependency graph looks up and the contract is the only
/// thing that says what the service offers.
///
/// Anything that is not that exact shape returns nothing rather than a partial
/// service: a binding that merely mentions `createDecorator` is not one.
pub(crate) fn Fn(Each:&ast::VariableDeclarator<'_>) -> Option<Service> {

	let Name = match &Each.id {
		ast::BindingPattern::BindingIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => return None,
	};

	let Call = match &Each.init {
		Some(ast::Expression::CallExpression(Call)) => Call,

		_ => return None,
	};

	match &Call.callee {
		ast::Expression::Identifier(Identifier)

			if Identifier.name.as_str() == "createDecorator" => {},

		_ => return None,
	}

	let Contract =
		match Call.type_arguments.as_ref().and_then(|Each| Each.params.first())

		{
			Some(ast::TSType::TSTypeReference(Reference)) => {
				match &Reference.type_name {
					ast::TSTypeName::IdentifierReference(Identifier) => {
						Identifier.name.as_str().to_string()
					},

					_ => return None,
				}
			},

			_ => return None,
		};

	Some(Service {
		Contract,
		Identity:match Call.arguments.first() {
			Some(ast::Argument::StringLiteral(Text)) => {
				M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			_ => return None,
		},
		Name,
	})
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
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
