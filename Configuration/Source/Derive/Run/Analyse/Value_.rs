//! # Derive::Run::Analyse::Value_: Collect every type one expression constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one expression constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared contract.

/// Collect every type one expression constructs or names.
pub(crate) fn Fn(Expression:&Expression, Into:&mut Vec<String>) {
	match Expression {
		crate::Derive::Editor::Project::Expression::Expression::Enum::Construct { Type, Argument } => {
			Into.push(Type.clone());

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Member { Target, .. } => Fn(Target, Into),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Compare { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Logic { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Concat { Left, Right } => {
			Fn(Left, Into);

			Fn(Right, Into);
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Call { Argument, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Method { Argument, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Intrinsic { Argument, .. } => {
			for Each in Argument {
				Fn(Each, Into);
			}
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Not { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::IsNone { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Some { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Narrowed { Value, .. } => Fn(Value, Into),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Length { Target } => Fn(Target, Into),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Invoke { Callee, Argument } => {
			Fn(Callee, Into);

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Record { Field } => {
			for Each in Field {
				Fn(&Each.Value, Into);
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

use crate::Derive::Run::Entry::Record::Fn as Record;
