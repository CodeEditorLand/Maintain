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
		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Construct {
			Type,

			Argument,
		} => {
			Into.push(Type.clone());

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Member {
			Target,
			..
		} => Fn(Target, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Arithmetic {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Compare {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Logic {
			Left,

			Right,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Concat {
			Left,

			Right,
		} => {
			Fn(Left, Into);

			Fn(Right, Into);
		},

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Call {
			Argument,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Method {
			Argument,
			..
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Intrinsic {
			Argument,
			..
		} => {
			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Int32Coerce {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Not { Value }
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::IsNone {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Some {
			Value,
		}
		| ::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Narrowed {
			Value,
			..
		} => Fn(Value, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Length {
			Target,
		} => Fn(Target, Into),

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Invoke {
			Callee,

			Argument,
		} => {
			Fn(Callee, Into);

			for Each in Argument {
				Fn(Each, Into);
			}
		},

		::DeriveEditor::Editor::Project::Expression::Expression::ExpressionExpression::Record {
			Field,
		} => {
			for Each in Field {
				Fn(&Each.Value, Into);
			}
		},

		_ => {},
	}
}

use ::DeriveEditor::Editor::Project::{
	Expression::Expression::ExpressionExpression,
	Model::Type::ProjectModelRow as Type,
};

use crate::Run::Entry::Record::Fn;
