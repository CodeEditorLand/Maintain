//! # Gate::Generation::Check::Generation_Collision_Check: the generation collision check: one producer per output path or section; report-mode findings are validated but do not fail the check
//!
//! ## Contract
//!
//! - `Fn`: the generation collision check: one producer per output path or
//!   section; report-mode findings are validated but do not fail the check.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation collision check: one producer per output path or section;
/// report-mode findings are validated but do not fail the check.
pub fn Fn() -> Result<(), String> {
	crate::Gate::Generation::At::Generation_Collision_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
