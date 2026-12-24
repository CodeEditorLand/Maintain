//! # Derive::Editor::Lower::Statement::One: Lower one statement into zero or more instructions.
//!
//! ## Contract
//!
//! - `Fn`: Lower one statement into zero or more instructions.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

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

			Ok(vec![crate::Derive::Editor::Project::Expression::Instruction::Enum::Return { Value:Coerce(Value, Scope) }])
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

			Ok(vec![crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Condition, Body }])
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
									return Ok(vec![crate::Derive::Editor::Project::Expression::Instruction::Enum::Push {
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

use crate::Derive::Editor::Lower::Statement::Block::Fn as Block;

use crate::Derive::Editor::Lower::Binding::Bind::Fn as Bind;

use crate::Derive::Editor::Lower::Statement::For_::Fn as For_;

use crate::Derive::Editor::Lower::Statement::Update_::Fn as Update_;

use crate::Derive::Editor::Lower::Statement::Conditional::Fn as Conditional;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;

use crate::Derive::Editor::Lower::Expression::Coerce::Fn as Coerce;
