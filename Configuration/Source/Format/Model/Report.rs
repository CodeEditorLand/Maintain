//! # Format::Model::Report: everything one run found and everything it did
//!
//! ## Contract
//!
//! - `Struct`: the walk's `Targets` and the native passes' `Outcomes` in one
//!   value.
//! - `MUST` keep `Targets` and `Outcomes` separate; neither is derived from the
//!   other (mechanism: two independent fields).
//! - Refuses a summary string, a total and behaviour (mechanism: type only
//!   holds two lists and has no methods).
//!
//! ## Limits
//!
//! - Does not claim the work of external programs; they report an exit code,
//!   not a file list.
//! - Does not count or render anything; `Show` derives every line.
//!
//! Because: `--DryRun` must print the list the run would use, so targets and
//! outcomes are printed by one renderer.

/// Everything one run found and everything it did.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Every file and pass the walk found, sorted by path.
	pub Targets:Vec<crate::Format::Target::Struct>,

	/// What every native pass did, in the order it ran.
	pub Outcomes:Vec<crate::Format::Outcome::Struct>,
}
