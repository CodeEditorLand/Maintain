//! # Gate::Check::Contract::Reports::Declarations: Parse one `Error` and one `Flag` declaration and require two rows.
//!
//! ## Contract
//!
//! - `Fn`: Parse one `Error` and one `Flag` declaration and require two rows.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Parse one `Error` and one `Flag` declaration and require two rows.
pub fn Fn() -> Result<(), String> {
	let Rows = Factory::Declaration::All::Fn(
		r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
		Declare! { Flag Gate { Value: "on" } }
	"#,
	)?;

	match Rows.len() == 2 {
		true => Ok(()),

		false => Err(format!("expected two declarations, got {}", Rows.len())),
	}
}
