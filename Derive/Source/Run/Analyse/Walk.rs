//! # Derive::Run::Analyse::Walk: Collect every type one instruction constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one instruction constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared
//!   contract.

/// Collect every type one instruction constructs or names.
pub fn Fn(Instruction:&Instruction, Into:&mut Vec<String>) {
	match Instruction {
		crate::Editor::Project::Expression::Instruction::Enum::Return { Value }

		| crate::Editor::Project::Expression::Instruction::Enum::Let { Value, .. }

		| crate::Editor::Project::Expression::Instruction::Enum::Assign { Value, .. } => Value_(Value, Into),

		crate::Editor::Project::Expression::Instruction::Enum::If { Condition, Then, Otherwise } => {
			Value_(Condition, Into);

			for Each in Then {
				Fn(Each, Into);
			}

			for Each in Otherwise {
				Fn(Each, Into);
			}
		},

		crate::Editor::Project::Expression::Instruction::Enum::While { Condition, Body } => {
			Value_(Condition, Into);

			for Each in Body {
				Fn(Each, Into);
			}
		},

		_ => {},
	}
}
use crate::Editor::Extract;
use crate::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Editor::Project::Contract::Span::Struct as Span;
use crate::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Editor::Project::Model::Type::Struct as Type;
use crate::Run::Analyse::Value_::Fn as Value_;
