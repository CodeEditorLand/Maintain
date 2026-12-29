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
pub(crate) fn Fn(Instruction:&Instruction, Into:&mut Vec<String>) {
	match Instruction {
		::Derive::Editor::Project::Expression::Instruction::Enum::Return { Value }

		| ::Derive::Editor::Project::Expression::Instruction::Enum::Let { Value, .. }

		| ::Derive::Editor::Project::Expression::Instruction::Enum::Assign { Value, .. } => Value_(Value, Into),

		::Derive::Editor::Project::Expression::Instruction::Enum::If { Condition, Then, Otherwise } => {
			Value_(Condition, Into);

			for Each in Then {
				Fn(Each, Into);
			}

			for Each in Otherwise {
				Fn(Each, Into);
			}
		},

		::Derive::Editor::Project::Expression::Instruction::Enum::While { Condition, Body } => {
			Value_(Condition, Into);

			for Each in Body {
				Fn(Each, Into);
			}
		},

		_ => {},
	}
}
use ::Derive::Editor::Extract;
use ::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use ::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use ::Derive::Editor::Project::Contract::Span::Struct as Span;
use ::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use ::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use ::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Run::Analyse::Value_::Fn as Value_;
