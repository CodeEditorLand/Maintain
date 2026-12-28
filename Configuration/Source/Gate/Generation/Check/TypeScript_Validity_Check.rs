//! # Gate::Generation::Check::TypeScript_Validity_Check: The generated TypeScript validity check: every generated `.ts` output in
//!
//! ## Contract
//!
//! - `Fn`: The generated TypeScript validity check: every generated `.ts`
//!   output in
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generated TypeScript validity check: every generated `.ts` output in
/// the generation ledger type-checks through the shared tsrs gate at its real
/// path.
pub fn Fn() -> Result<(), String> {

	crate::Gate::Generation::At::TypeScript_Validity_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
