//! # DeriveRun::Run::Analyse::Walk: Collect every type one instruction constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one instruction constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Analyse`; the parent module owns the shared
//!   contract.

/// Collect every type one instruction constructs or names.
pub fn Fn(Instruction:&Instruction, Into:&mut Vec<String>) {
	match Instruction {
		::DeriveEditor::Editor::Project::Expression::Instruction::ExpressionInstruction::Return {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Instruction::ExpressionInstruction::Let {
			Value,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Instruction::ExpressionInstruction::Assign {
			Value,
			..
		} => Value_(Value, Into),

		::DeriveEditor::Editor::Project::Expression::Instruction::ExpressionInstruction::If {
			Condition,

			Then,

			Otherwise,
		} => {
			Value_(Condition, Into);

			for Each in Then {
				Fn(Each, Into);
			}

			for Each in Otherwise {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Instruction::ExpressionInstruction::While {
			Condition,

			Body,
		} => {
			Value_(Condition, Into);

			for Each in Body {
				Fn(Each, Into);
			}
		},

		_ => {},
	}
}

use ::DeriveEditor::Editor::Project::Expression::{
	Expression::ExpressionExpression as Expression,
	Instruction::ExpressionInstruction as Instruction,
};

use crate::Run::Analyse::Value_::Fn;
