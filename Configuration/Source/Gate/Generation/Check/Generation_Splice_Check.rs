//! # Gate::Generation::Check::Generation_Splice_Check: The generation splice check: manual code-text splicing is allowlisted only
//!
//! ## Contract
//!
//! - `Fn`: The generation splice check: manual code-text splicing is
//!   allowlisted only
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation splice check: manual code-text splicing is allowlisted only
/// for the sources the generation ledger names explicitly.
pub fn Fn() -> Result<(), String> {

	crate::Gate::Generation::At::Generation_Splice_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
