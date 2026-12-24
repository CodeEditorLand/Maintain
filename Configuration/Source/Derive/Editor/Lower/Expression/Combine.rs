//! # Derive::Editor::Lower::Expression::Combine: Whether two projected types are numeric, and in which domain.
//!
//! ## Contract
//!
//! - `Fn`: Whether two projected types are numeric, and in which domain.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

use crate::Derive::Editor::Lower::Contract::Number::Const as Number;

/// Whether two projected types are numeric, and in which domain.
///
/// A literal is `Number` until a context fixes it, so it adopts the other
/// operand's domain. Two different concrete domains are refused: emitting
/// arithmetic between `u32` and `i32` would be a Rust type error inside
/// generated code rather than a refusal a reader can act on.
pub(crate) fn Fn(Left:&str, Right:&str) -> Result<&'static str, Refusal> {
	let Numeric = |Each:&str| matches!(Each, "U32" | "I32" | Number);

	match (Numeric(Left), Numeric(Right)) {
		(true, true) => {},

		_ => {
			return Err(Refusal::New(format!(
				"arithmetic between `{Left}` and `{Right}` is outside the P0 \
				 vocabulary: only numeric operands are lowered"
			)));
		},
	}

	match (Left, Right) {
		(Number, Number) => Ok(Number),

		(Number, "U32") | ("U32", Number) => Ok("U32"),

		(Number, "I32") | ("I32", Number) => Ok("I32"),

		("U32", "U32") => Ok("U32"),

		("I32", "I32") => Ok("I32"),

		_ => {
			Err(Refusal::New(format!(
				"arithmetic between `{Left}` and `{Right}` mixes two numeric \
				 domains"
			)))
		},
	}
}
