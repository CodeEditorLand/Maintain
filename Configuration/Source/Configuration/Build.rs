//! # Configuration::Build: the build command of one profile
//!
//! ## What this is
//!
//! Looks up the build command template the configuration declares for a
//! profile name.
//!
//! ## Why it exists
//!
//! The command is a template in the file, not a string in the code, so a
//! maintainer can change how the tree is built without a rebuild. One lookup
//! means every reader resolves the same command.
//!
//! ## What it refuses
//!
//! - A hardcoded command: the template is the authority.
//! - A guessed profile kind: the name is used as the key.
//! - A default: a missing template is `None`, and the caller says so.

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
	Configuration:&crate::Configuration::Struct,

	Name:&str,
) -> Option<String> {
	Configuration.BuildCommands.as_ref()?.get(Name).cloned()
}
