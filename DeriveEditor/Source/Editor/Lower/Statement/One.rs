//! # DeriveEditor::Editor::Lower::Statement::One: Lower one statement into zero or more instructions.
//!
//! ## Contract
//!
//! - `Fn`: Lower one statement into zero or more instructions.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module owns the
//!   shared contract.

/// Lower one statement into zero or more instructions.
///
/// # Errors
///
/// Returns a `Refusal` when the statement or one of its expressions is outside
/// the vocabulary.
pub fn Fn(
	Node:&ast::Statement<'_>,

	Scope:&mut Scope,
) -> Result<Vec<Instruction>, Refusal> {
	match Node {
		ast::Statement::ReturnStatement(Return) => {
			let Value = match &Return.argument {
				Some(Value) => Value_(Value, Scope)?,

				None => {
					return Err(Refusal::New(
						"`return` without a value: the consumer has no \
						 unit-returning operation in P0",
					));
				},
			};

			Ok(vec![
				crate::Editor::Project::Expression::Instruction::Enum::Return {
					Value:Coerce(Value, Scope),
				},
			])
		},

		ast::Statement::IfStatement(If) => Ok(vec![Conditional(If, Scope)?]),

		ast::Statement::WhileStatement(While) => {
			let Condition = Value_(&While.test, Scope)?;

			let Body = match &While.body {
				ast::Statement::BlockStatement(Inner) => {
					Block(&Inner.body, Scope)?
				},

				Other => {
					let mut Working = Scope.clone();

					Fn(Other, &mut Working)?
				},
			};

			Ok(vec![
				crate::Editor::Project::Expression::Instruction::Enum::While {
					Condition,
					Body,
				},
			])
		},

		ast::Statement::ForStatement(For) => For_(For, Scope),

		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, Scope),

		ast::Statement::VariableDeclaration(Declaration) => {
			Bind(&Declaration.declarations, Scope)
		},

		ast::Statement::ExpressionStatement(Expression) => {
			// `target.push(value);` is an instruction, not an assignment: the
			// source discards the returned length and mutates the array.
			match &Expression.expression {
				ast::Expression::CallExpression(Call) => {
					match &Call.callee {
						ast::Expression::StaticMemberExpression(Member) => {
							match Member.property.name.as_str() == "push" {
								true => {
									return Ok(vec![crate::Editor::Project::Expression::Instruction::Enum::Push {
										Target:Value_(&Member.object, Scope)?,

										Value:match Call.arguments.first() {
											Some(Each) => {
												Value_(
													Each.to_expression(),

													Scope,
												)?
											},

											None => {
												return Err(Refusal::New(
													"`push()` without an argument \
													 is outside the P0 vocabulary"
														.to_string(),
												));
											},
										},
									}]);
								},

								false => {},
							}
						},

						_ => {},
					}
				},

				_ => {},
			}

			Update_(&Expression.expression, Scope)
		},

		_ => {
			Err(Refusal::New(
				"a statement other than `return`, `if`, a block or a variable \
				 declaration is outside the P0 vocabulary",
			))
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Binding::Bind::Fn as Bind,
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Expression::Coerce::Fn as Coerce,
		Statement::{
			Block::Fn as Block,
			Conditional::Fn as Conditional,
			For_::Fn as For_,
			Update_::Fn as Update_,
			Value_::Fn as Value_,
		},
	},
	Project::{
		Expression::{
			Arithmetic::Enum as Arithmetic,
			Comparison::Enum as Comparison,
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
			Intrinsic::Enum as Intrinsic,
			Logic::Enum as Logic,
		},
		Model::RecordField::Struct as RecordField,
	},
};
