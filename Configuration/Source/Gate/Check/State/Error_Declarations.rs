//! # Gate::Check::State::Checks::Error_Declarations: Parse one error declaration and require one row.
//!
//! ## Contract
//!
//! - `Fn`: Parse one error declaration and require one row.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Parse one error declaration and require one row.
pub fn Fn() -> Result<(), String> {
	let Rows = Factory::Declaration::Errors::Fn(
		r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
	"#,
	)?;

	match Rows.len() == 1 {
		true => Ok(()),

		false => {
			Err(format!("expected one error declaration, got {}", Rows.len()))
		},
	}
}
