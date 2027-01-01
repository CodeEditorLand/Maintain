//! # Script::Contract::Action: the closed set of `Profile` operations
//!
//! ## Contract
//!
//! - `ContractActionEnum`: the five `Profile` actions: `List`, `Show`, `Validate`,
//!   `Workbenches` and `Features`.
//! - `MUST` accept only these five command words; an unknown word is a clap
//!   parse error because there is no catch-all variant.
//! - `MUST` expose every variant under its PascalCase `#[value(name)]`, so the
//!   command surface matches the rest of `Maintain`.
//!
//! ## Limits
//!
//! - Names what to print, never how: the `Profile` module owns the output.
//! - Does not require a profile name: `Profile::Show` and `Profile::Validate`
//!   refuse a missing one.

/// One operation the `Profile` script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ContractActionEnum {

	/// List every build profile.
	#[value(name = "List")]
	List,

	/// Show one build profile.
	#[value(name = "Show")]
	Show,

	/// Validate one build profile.
	#[value(name = "Validate")]
	Validate,

	/// List every workbench.
	#[value(name = "Workbenches")]
	Workbenches,

	/// List every feature.
	#[value(name = "Features")]
	Features,
}

use clap::ValueEnum;
