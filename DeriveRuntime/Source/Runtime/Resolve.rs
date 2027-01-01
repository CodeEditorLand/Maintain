//! # DeriveRuntime::Runtime::Resolve: an exact pin against an acquired cache
//!
//! ## Contract
//!
//! - `Fn(Entries:&[Entry::ProjectEntryRow], Requirement:&str, Arch:&str) ->
//!   Type<Resolution::ProjectResolution>`: find the entry for `Arch` and the
//!   requirement's major, and return whether its `Version` equals the
//!   requirement exactly.
//! - `MUST` strip one leading `v` from `Requirement` before comparing
//!   (mechanism: `trim_start_matches('v')`).
//! - Refuses a `Requirement` whose first `.`-separated segment is not a `u32`
//!   major (mechanism: `Enum::Refused` from `Fn`).
//!
//! ## Limits
//!
//! - A newer or older patch does not satisfy an exact pin: `Satisfied` is false
//!   and `Actual` reports what the cache holds.
//! - An absent major yields `Actual: None` and `Satisfied: false`, not an
//!   error.
//!
//! Because: a construction that recorded "Node 24" would be reproducible in
//! name only; the resolution makes the pin and the artifact a value that can
//! be asserted, printed and stored.

/// Check one exact requirement against one architecture.
///
/// # Errors
///
/// Returns `Enum::Refused` when `Requirement` does not begin with a `u32`
/// major version.
pub fn Fn(
	Entries: &[Entry::ProjectEntryRow],

	Requirement: &str,

	Arch: &str,
) -> ErrorResultType<Resolution::ProjectResolution> {
	let Requirement = Requirement.trim_start_matches('v').to_string();

	let Major = match Requirement
		.split('.')
		.next()
		.and_then(|Each| Each.parse::<u32>().ok())
	{
		Some(Each) => Each,

		None => {
			return Err(RuntimeErrorEnum::Refused(format!(
				"`{Requirement}` does not begin with a major version"
			)));
		},
	};

	let Actual = Entries
		.iter()
		.find(|Each| Each.Arch == Arch && Each.Major == Major)
		.map(|Each| Each.Version.clone());

	Ok(Resolution::ProjectResolution {
		Satisfied: Actual.as_deref() == Some(Requirement.as_str()),

		Actual,

		Arch: Arch.to_string(),

		Requirement,
	})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::Project::{Entry, Resolution};
