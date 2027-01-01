//! # DeriveEditor::Editor::Extract::Projection::Mutated: Collect every name the body appends to or assigns.
//!
//! ## Contract
//!
//! - `Fn`: Collect every name the body appends to or assigns.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module
//!   owns the shared contract.

/// Collect every name the body appends to or assigns.
///
/// Used only to decide which parameters need a `mut` binding. The consumer
/// never sees the body, and a parameter that is never written must not be
/// declared mutable - a warning the source does not earn.
pub fn Fn(Instructions: &[Instruction], Into: &mut BBTreeSet<String>) {
	for Each in Instructions {
		match Each {
			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Push { Target, .. } => {
				match Target {
					crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Editor::Project::Expression::{
	Expression::ExpressionExpression as Expression,
	Instruction::ExpressionInstruction as Instruction,
};
