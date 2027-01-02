//! # Gate::Check::Contract::Reports::Report_Error_Line: Require `Evidential::Record::Error_Line::Fn` to format the tab-separated error line.
//!
//! ## Contract
//!
//! - `Fn`: Require `Evidential::Record::Error_Line::Fn` to format the
//!   tab-separated error line.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Require `Evidential::Record::Error_Line::Fn` to format the tab-separated
/// error line.
pub fn Fn() -> Result<(), String> {
	let Line =
		Evidential::Record::Error_Line::Fn("E1", "gate-fail", "gate", "detail");

	match Line == "error	E1	gate-fail	gate	detail" {
		true => Ok(()),

		false => Err(format!("unexpected error line `{Line}`")),
	}
}
