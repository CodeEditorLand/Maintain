//! # Configuration::Build: the build command of one profile
//!
//! ## Contract
//!
//! - `Fn(Configuration, Name) -> Option<String>`: the build command template
//!   `Configuration.BuildCommands` declares under `Name`.
//! - `MUST NOT` invent a command: an absent `BuildCommands` block or an absent
//!   `Name` is `None` (mechanism: `Option` and `?`).
//!
//! ## Limits
//!
//! - Does not fall back to a kind-derived command or a literal default; the
//!   build orchestrator owns that fallback.
//! - Does not resolve profile aliases; `Name` is used as the map key verbatim.
//! - Does not validate that the template names a real executable.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

/// The build command template declared for one profile.
pub fn Fn(
	Configuration: &crate::Configuration::MaintainConfigurationRow,

	Name: &str,
) -> Option<String> {
	Configuration.BuildCommands.as_ref()?.get(Name).cloned()
}
