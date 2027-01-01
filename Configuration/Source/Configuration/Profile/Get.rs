//! # Configuration::Profile::Get: one profile by name
//!
//! ## Contract
//!
//! - `Fn(Configuration, Name) -> Option<&Profile::ConfigurationProfileRow>`:
//!   the profile `Configuration.Profiles` stores under `Name`, borrowed.
//! - `MUST NOT` panic on a miss: an absent name is `None` (mechanism:
//!   `BBTreeMap::get` returning `Option`).
//!
//! ## Limits
//!
//! - Does not resolve an alias: the caller resolves it first.
//! - Does not copy the profile; the borrow is tied to `Configuration`.

/// One profile, borrowed from the configuration.
pub fn Fn<'a>(
	Configuration: &'a crate::Configuration::MaintainConfigurationRow,

	Name: &str,
) -> Option<&'a crate::Configuration::Profile::ConfigurationProfileRow> {
	Configuration.Profiles.get(Name)
}
