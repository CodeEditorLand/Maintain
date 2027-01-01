//! # DeriveEditor::Editor::Lower::Binding::Assigned_: Every name assigned anywhere in one block, including inside `if` arms.
//!
//! ## Contract
//!
//! - `Fn`: Every name assigned anywhere in one block, including inside `if`
//!   arms.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Binding`; the parent module owns
//!   the shared contract.

/// Every name assigned anywhere in one block, including inside `if` arms.
pub fn Fn(Nodes: &[Instruction], Into: &mut BBTreeSet<String>) {
	for Each in Nodes {
		match Each {
			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Push { Target, .. } => {
				match Target {
					crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Editor::{
	Lower::Statement::Assign::Fn as Assign,
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Instruction::ExpressionInstruction as Instruction,
	},
};
