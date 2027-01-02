//! # Gate::Check::Contract::Reports::Store_Emit: Require empty cfg inputs to produce no emitted flags.
//!
//! ## Contract
//!
//! - `Fn`: Require empty cfg inputs to produce no emitted flags.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Require empty cfg inputs to produce no emitted flags.
pub fn Fn() -> Result<(), String> {
	match Store::Build::Emit::Cfg_Flags_From::Fn(&[], &[]).is_empty() {
		true => Ok(()),

		false => Err(String::from("empty cfg inputs produced output")),
	}
}
