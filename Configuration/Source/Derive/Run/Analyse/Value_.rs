//! # Derive::Run::Analyse::Value_: Collect every type one expression constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one expression constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared
//!   contract.

/// Collect every type one expression constructs or names.
pub(crate) fn Fn(Expression:&Expression, Into:&mut Vec<String>) {
	match Expression {
		::Derive::Editor::Project::Expression::Expression::Enum::Construct { Type, Argument } => {
			Into.push(Type.clone());

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::Derive::Editor::Project::Expression::Expression::Enum::Member { Target, .. } => Fn(Target, Into),

		::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic { Left, Right, .. }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Compare { Left, Right, .. }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Logic { Left, Right, .. }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Concat { Left, Right } => {
			Fn(Left, Into);

			Fn(Right, Into);
		},

		::Derive::Editor::Project::Expression::Expression::Enum::Call { Argument, .. }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Method { Argument, .. }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Intrinsic { Argument, .. } => {
			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce { Value }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Not { Value }

		| ::Derive::Editor::Project::Expression::Expression::Enum::IsNone { Value }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Some { Value }

		| ::Derive::Editor::Project::Expression::Expression::Enum::Narrowed { Value, .. } => Fn(Value, Into),

		::Derive::Editor::Project::Expression::Expression::Enum::Length { Target } => Fn(Target, Into),

		::Derive::Editor::Project::Expression::Expression::Enum::Invoke { Callee, Argument } => {
			Fn(Callee, Into);

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::Derive::Editor::Project::Expression::Expression::Enum::Record { Field } => {
			for Each in Field {
				Fn(&Each.Value, Into);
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
use crate::Derive::Run::Entry::Record::Fn as Record;
