//! # Gate::Generation::Check::Generation_Provenance_Freshness_Check: the provenance freshness check
//!
//! ## Contract
//!
//! - `Fn`: verify the provenance columns, certificate links, declared banners
//!   and every recorded input/output SHA-256 through `Provenance::Check`; name
//!   the first finding with its exact regeneration step and the total count.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract. Semantic re-derivation stays with each generator's own check.

/// Verify provenance metadata and recorded digests.
pub fn Fn() -> Result<(), String> {

	crate::Provenance::Check::Gate(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
