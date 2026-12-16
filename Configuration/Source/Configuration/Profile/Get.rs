//! # Configuration::Profile::Get: one profile by name
//!
//! ## What this is
//!
//! Looks a profile up by the name the configuration declares.
//!
//! ## Why it exists
//!
//! Every verb that reads one profile asks the same question, and a verb that
//! indexes the map directly panics on a miss. One lookup means a miss is an
//! `Option` everywhere.
//!
//! ## What it refuses
//!
//! - A panic on a miss: the answer is `None`.
//! - An alias resolution: the caller resolves the alias first.
//! - A copy: the profile borrows from the configuration.

/// One profile, borrowed from the configuration.
pub fn Fn<'a>(
	Configuration:&'a crate::Configuration::Struct,

	Name:&str,
) -> Option<&'a crate::Configuration::Profile::Struct> {
	Configuration.Profiles.get(Name)
}
