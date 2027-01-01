//! # DeriveEditor::Editor::Extract::Projection::Inferred: Collect every returned expression, descending into both arms and loops.
//!
//! ## Contract
//!
//! - `Fn`: Collect every returned expression, descending into both arms and
//!   loops.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module
//!   owns the shared contract.

/// Collect every returned expression, descending into both arms and loops.
///
/// Used only to infer a result type the source did not state: one return states
/// the type, and more than one is a union the vocabulary will not invent.
pub fn Fn(Instructions: &[Instruction], Into: &mut Vec<Expression>) {
	for Each in Instructions {
		match Each {
			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Return {
				Value,
			} => Into.push(Value.clone()),

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::If {
				Then,

				Otherwise,
				..
			} => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::While {
				Body,
				..
			} => Fn(Body, Into),

			_ => {},
		}
	}
}

use crate::Editor::Project::Expression::{
	Expression::ExpressionExpression as Expression,
	Instruction::ExpressionInstruction as Instruction,
};
