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

use crate::Derive::{
	Editor::{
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
	},
	Run::Analyse::Value_::Fn as Value_,
};
