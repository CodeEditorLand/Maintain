//! # Derive::Editor::Lower::Expression::Coerce: Coerce a value to the operation's declared result domain.
//!
//! ## Contract
//!
//! - `Fn`: Coerce a value to the operation's declared result domain.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

/// Coerce a value to the operation's declared result domain.
///
/// Promotes a non-optional value to `Some` when the declared result is
/// optional, and wraps a `U32` or `Number` value in `Int32Coerce` when the
/// declared result is `I32`.
pub(crate) fn Fn(Value:Expression, Scope:&Scope) -> Expression {
	// A value reaching an optional result is promoted exactly as an optional
	// parameter promotes at the call: TypeScript lets `Range` flow into
	// `Range | null`, Rust does not.
	if Scope.Return.starts_with("Option:") {
		match Scope.TypeOf(&Value).as_deref() {
			Some(Type) if Type.starts_with("Option:") => return Value,

			Some("Null") => return Value,

			_ => {
				return crate::Derive::Editor::Project::Expression::Expression::Enum::Some { Value:Box::new(Value) };
			},
		}
	}

	match (Scope.Return.as_str(), Scope.TypeOf(&Value).as_deref()) {
		// A literal's domain is not fixed until its context is, so a `Number`
		// reaching an `I32` result is coerced exactly as a `U32` is.
		("I32", Some("U32")) | ("I32", Some("Number")) => {
			crate::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce { Value:Box::new(Value) }
		},

		_ => Value,
	}
}
