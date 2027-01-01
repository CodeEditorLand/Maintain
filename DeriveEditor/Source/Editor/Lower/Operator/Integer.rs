//! # DeriveEditor::Editor::Lower::Operator::Integer: One integer literal, exactly as written.
//!
//! ## Contract
//!
//! - `Fn`: One integer literal, exactly as written.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// One integer literal, exactly as written.
pub fn Fn(Value:f64) -> Result<i64, Refusal> {

	let Exact = Value.is_finite()

		&& Value.fract() == 0.0
		&& Value >= (i64::MIN as f64)

		&& Value <= (i64::MAX as f64);

	match Exact {
		true => Ok(Value as i64),

		false => {
			Err(Refusal::New(format!(
				"the numeric literal `{Value}` is not an integer in the i64 \
				 domain"
			)))
		},
	}
}

use crate::Editor::Lower::Contract::Refusal::ContractRefusal as Refusal;
