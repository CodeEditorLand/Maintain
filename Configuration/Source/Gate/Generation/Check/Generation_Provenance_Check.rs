//! # Gate::Generation::Check::Generation_Provenance_Check: The generation provenance check: generated `.rs`/`.ts`/`.md` outputs carry
//!
//! ## Contract
//!
//! - `Fn`: The generation provenance check: generated `.rs`/`.ts`/`.md` outputs
//!   carry
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation provenance check: generated `.rs`/`.ts`/`.md` outputs carry
/// the producer banner.
pub fn Fn() -> Result<(), String> {

	crate::Gate::Generation::At::Generation_Provenance_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
