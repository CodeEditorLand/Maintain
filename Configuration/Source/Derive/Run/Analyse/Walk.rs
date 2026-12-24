//! # Derive::Run::Analyse::Walk: Collect every type one instruction constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one instruction constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared contract.

/// Collect every type one instruction constructs or names.
pub(crate) fn Fn(Instruction:&Instruction, Into:&mut Vec<String>) {
	match Instruction {
		crate::Derive::Editor::Project::Expression::Instruction::Enum::Return { Value }
		| crate::Derive::Editor::Project::Expression::Instruction::Enum::Let { Value, .. }
		| crate::Derive::Editor::Project::Expression::Instruction::Enum::Assign { Value, .. } => Value_(Value, Into),

		crate::Derive::Editor::Project::Expression::Instruction::Enum::If { Condition, Then, Otherwise } => {
			Value_(Condition, Into);

			for Each in Then {
				Fn(Each, Into);
			}

			for Each in Otherwise {
				Fn(Each, Into);
			}
		},

		crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Condition, Body } => {
			Value_(Condition, Into);

			for Each in Body {
				Fn(Each, Into);
			}
		},

		_ => {},
	}
}

use crate::Derive::Editor::Extract;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;

use crate::Derive::Run::Analyse::Value_::Fn as Value_;
