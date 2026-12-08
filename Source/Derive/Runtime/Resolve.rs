//! # Derive::Runtime::Resolve: an exact pin against an acquired cache
//!
//! ## What this is
//!
//! Answers one question: does this architecture's cache hold exactly the
//! version a construction requires?
//!
//! ## Why it exists
//!
//! The cache is keyed by major and its values move with every patch bump. A
//! construction that recorded "Node 24" would be reproducible in name only; the
//! resolution makes the difference between the pin and the artifact a value
//! that can be asserted, printed and stored.
//!
//! ## What it refuses
//!
//! - A newer patch standing in for the pin.
//! - An absent major reported as satisfied by default.

use super::Project::{Entry, Resolution};
use crate::Runtime::Error::{Enum, Result::Type};

/// Check one exact requirement against one architecture.
pub fn Fn(
	Entries:&[Entry::Struct],

	Requirement:&str,

	Arch:&str,
) -> Type<Resolution::Struct> {
	let Requirement = Requirement.trim_start_matches('v').to_string();

	let Major = match Requirement
		.split('.')
		.next()
		.and_then(|Each| Each.parse::<u32>().ok())
	{
		Some(Each) => Each,

		None => {
			return Err(Enum::Refused(format!(
				"`{Requirement}` does not begin with a major version"
			)));
		},
	};

	let Actual = Entries
		.iter()
		.find(|Each| Each.Arch == Arch && Each.Major == Major)
		.map(|Each| Each.Version.clone());

	Ok(Resolution::Struct {
		Satisfied:Actual.as_deref() == Some(Requirement.as_str()),

		Requirement,

		Arch:Arch.to_string(),

		Actual,
	})
}
