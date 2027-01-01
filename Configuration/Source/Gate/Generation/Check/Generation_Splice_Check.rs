//! # Gate::Generation::Check::Generation_Splice_Check: The generation emission check: manual executable-source emission is refused unless exempted or baselined
//!
//! ## Contract
//!
//! - `Fn`: The generation emission check over the live generation ledger:
//!   manual executable-source emission is checked through typed exemptions,
//!   the AST marker scan and the committed per-source/per-pattern baseline.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation emission check: manual executable-source emission is refused
/// unless the source is typed-exempt, mechanism-exempt or within its committed
/// baseline.
pub fn Fn() -> Result<(), String> {

	crate::Gate::Generation::At::Generation_Splice_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}
