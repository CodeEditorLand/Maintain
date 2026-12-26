//! # Gate::Generation::Check::Generation_Registry_Check: The generation registry check: every discovered generator appears once with
//!
//! ## Contract
//!
//! - `Fn`: The generation registry check: every discovered generator appears
//!   once with
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation registry check: every discovered generator appears once with
/// an existing source, no stale row, one producer per output and owner roots
/// spelled through `Common::Surface::Path`.
pub fn Fn() -> Result<(), String> {

	crate::Gate::Generation::At::Generation_Registry_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
