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
		::DeriveEditor::Editor::Project::Expression::Instruction::Enum::Return {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Instruction::Enum::Let {
			Value,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Instruction::Enum::Assign {
			Value,
			..
		} => Value_(Value, Into),

		::DeriveEditor::Editor::Project::Expression::Instruction::Enum::If {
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

		::DeriveEditor::Editor::Project::Expression::Instruction::Enum::While {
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

use ::DeriveEditor::Editor::{
	Extract,
		Project::{
			Contract::{
				Fingerprint::Struct as Fingerprint,
				SourceIdentity::Struct as SourceIdentity,
				Span::Struct as Span,
			},
			Expression::{
				Expression::Enum as Expression,
				Instruction::Enum as Instruction,
			},
			Model::Type::Struct as Type,
		},
};

use crate::{
	Run::Analyse::Value_::Fn as Value_,
};
