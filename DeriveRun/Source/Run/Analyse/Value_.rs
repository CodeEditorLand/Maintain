//! # DeriveRun::Run::Analyse::Value_: Collect every type one expression constructs or names.
//!
//! ## Contract
//!
//! - `Fn`: Collect every type one expression constructs or names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Analyse`; the parent module owns the shared
//!   contract.

/// Collect every type one expression constructs or names.
pub fn Fn(Expression:&Expression, Into:&mut Vec<String>) {
	match Expression {
		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Construct {
			Type,

			Argument,
		} => {
			Into.push(Type.clone());

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Member {
			Target,
			..
		} => Fn(Target, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Arithmetic {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Compare {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Logic {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Concat {
			Left,

			Right,
		} => {
			Fn(Left, Into);

			Fn(Right, Into);
		},

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Call {
			Argument,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Method {
			Argument,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Intrinsic {
			Argument,
			..
		} => {
			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Int32Coerce {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Not { Value }
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::IsNone {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Some {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::Enum::Narrowed {
			Value,
			..
		} => Fn(Value, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Length {
			Target,
		} => Fn(Target, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Invoke {
			Callee,

			Argument,
		} => {
			Fn(Callee, Into);

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::Enum::Record {
			Field,
		} => {
			for Each in Field {
				Fn(&Each.Value, Into);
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
	Run::Entry::Record::Fn as Record,
};
