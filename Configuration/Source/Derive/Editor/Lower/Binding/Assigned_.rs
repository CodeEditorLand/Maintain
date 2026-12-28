//! # Derive::Editor::Lower::Binding::Assigned_: Every name assigned anywhere in one block, including inside `if` arms.
//!
//! ## Contract
//!
//! - `Fn`: Every name assigned anywhere in one block, including inside `if`
//!   arms.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Binding`; the parent module owns the
//!   shared contract.

/// Every name assigned anywhere in one block, including inside `if` arms.
pub(crate) fn Fn(Nodes:&[Instruction], Into:&mut BBTreeSet<String>) {

	for Each in Nodes {
		match Each {
			crate::Derive::Editor::Project::Expression::Instruction::Enum::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::Push { Target, .. } => {
				match Target {
					crate::Derive::Editor::Project::Expression::Expression::Enum::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Derive::Editor::{
	Lower::Statement::Assign::Fn as Assign,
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
