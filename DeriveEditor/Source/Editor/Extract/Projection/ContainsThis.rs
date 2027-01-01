//! # DeriveEditor::Editor::Extract::Projection::ContainsThis: Whether one lowered expression reads the receiver.
//!
//! ## Contract
//!
//! - `Fn`: Whether one lowered expression reads the receiver.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Whether one lowered expression reads the receiver.
pub fn Fn(Value:&Expression) -> bool {

	match Value {
		crate::Editor::Project::Expression::Expression::ExpressionExpression::This => true,

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Member {
			Target,
			..
		} => Fn(Target),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Arithmetic {
			Left,

			Right,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Compare {
			Left,

			Right,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Logic {
			Left,

			Right,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Concat {
			Left,

			Right,
		} => Fn(Left) || Fn(Right),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Record {
			Field,
		} => Field.iter().any(|Each| Fn(&Each.Value)),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Local {
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Boolean {
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Number {
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Null
		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Text {
			..
		} => false,

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Int32Coerce {
			Value,
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Not { Value }

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::IsNone {
			Value,
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Some {
			Value,
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Narrowed {
			Value,
			..
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Length {
			Target,
		} => Fn(Target),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Invoke {
			Callee,

			Argument,
		} => Fn(Callee) || Argument.iter().any(Fn),

		// A closure captures its receiver lexically, so a body that reads
		// `this` makes the value holding the closure a receiver read too.
		crate::Editor::Project::Expression::Expression::ExpressionExpression::Lambda {
			Body,
			..
		} => Fn(Body),

		crate::Editor::Project::Expression::Expression::ExpressionExpression::Call {
			Argument,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Method {
			Argument,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Intrinsic {
			Argument,
			..
		}

		| crate::Editor::Project::Expression::Expression::ExpressionExpression::Construct {
			Argument,
			..
		} => Argument.iter().any(Fn),
	}
}

use crate::Editor::Project::Expression::Expression::ExpressionExpression;

use crate::Editor::Project::Expression::Expression::ExpressionExpression as Expression;
