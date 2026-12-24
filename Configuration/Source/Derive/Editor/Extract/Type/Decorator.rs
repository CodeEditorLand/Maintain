//! # Derive::Editor::Extract::Type::Decorator: The service one exported binding declares, when it declares one.
//!
//! ## Contract
//!
//! - `Fn`: The service one exported binding declares, when it declares one.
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
