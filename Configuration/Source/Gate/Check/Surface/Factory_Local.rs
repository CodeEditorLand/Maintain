//! # Gate::Check::Surface::Internal::Factory_Local: Parse one `Factory::Local` table from source and require one entry.
//!
//! ## Contract
//!
//! - `Fn`: Parse one `Factory::Local` table from source and require one entry.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Parse one `Factory::Local` table from source and require one entry.
pub fn Fn() -> Result<(), String> {
	let Table = Factory::Local::Compile::Fn(
		r#"
		L! {
			local M
			shape Gate(Value, At) = quote { (#Value).get(#At) };
		}
	"#,
	)?;

	match Table.len() == 1 {
		true => Ok(()),

		false => Err(format!("expected one local table, got {}", Table.len())),
	}
}
