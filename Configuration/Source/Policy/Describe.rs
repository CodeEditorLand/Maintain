//! # Policy::Describe: the one-line summary of a resolved policy
//!
//! ## Contract
//!
//! - `Fn(<Resolved>) -> String`: render `mode <mode> | roots <roots> | chain
//!   <count>` from `Resolved.Mode`, `Scope::Struct::Roots` and the length of
//!   `Registry::PolicyRegistry::Chain`.
//! - `MUST` name what it counts: the line labels `mode`, `roots` and `chain`.
//! - `MUST NOT` judge the policy: it reports the resolved fields only.
//!
//! ## Limits
//!
//! - Does not print `Scope::Extra`, the Cargo, npm, Python, Verify or Dangerous
//!   sections, or the chain entries themselves.
//! - Joins roots with `", "`; an empty root list prints an empty field.
//!
//! Because: a resolved policy is large and the first question is small, so
//! the verb prints one line instead of formatting its own summary.

/// Render the resolved mode, the scope roots and the chain length as
/// `mode <mode> | roots <roots> | chain <count>`.
pub fn Fn(Resolved:&MaintainPolicy) -> String {

	format!(
		"mode {} | roots {} | chain {}",

		Resolved.Mode,

		Resolved.Scope.Roots.join(", "),

		Resolved.Registry.Chain.len()
	)
}

use crate::Policy::MaintainPolicy;
