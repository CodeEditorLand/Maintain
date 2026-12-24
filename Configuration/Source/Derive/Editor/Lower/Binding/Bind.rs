//! # Derive::Editor::Lower::Binding::Bind: Lower one variable declaration into one binding per declarator.
//!
//! ## Contract
//!
//! - `Fn`: Lower one variable declaration into one binding per declarator.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Binding`; the parent module owns the shared contract.

/// Lower one variable declaration into one binding per declarator.
pub(crate) fn Fn(
	Declarations:&[ast::VariableDeclarator<'_>],

	Scope:&mut Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let mut Out = Vec::with_capacity(Declarations.len());

	for Each in Declarations {
		let Name = match &Each.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str().to_string()
			},

			_ => {
				return Err(Refusal::New(
					"a destructuring binding is outside the P0 vocabulary",
				));
			},
		};

		let Annotated = Each.type_annotation.as_deref();

		match &Each.init {
			Some(Value) => {
				let Value = Value_(Value, Scope)?;

				let Type = Scope
					.TypeOf(&Value)
					.unwrap_or_else(|| "Unknown".to_string());

				Scope.Local.insert(Name.clone(), Type);

				Out.push(crate::Derive::Editor::Project::Expression::Instruction::Enum::Let { Mutable:false, Name, Value });
			},

			// A binding with no initialiser is legal only when the annotation
			// names a primitive this vocabulary can spell and every branch
			// assigns before any read. rustc's definite-assignment analysis is
			// what proves the second half.
			None => {
				let Type = M!(Take_Some_Or(Declared(Annotated), Type, {
					return Err(Refusal::New(format!(
						"`{Name}` is declared without an initialiser and \
						 without a primitive annotation: the vocabulary \
						 cannot name its type"
					)));
				}));

				Scope.Local.insert(Name.clone(), Type.clone());

				Out.push(crate::Derive::Editor::Project::Expression::Instruction::Enum::Declare { Name, Type });
			},
		}
	}

	Ok(Out)
}

use oxc_ast::ast;

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Binding::Declared::Fn as Declared;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
