//! # Format::Rule::Keys::Apply: Read, transform, and write back when the text changed.
//!
//! ## Contract
//!
//! - `Fn`: Read, transform, and write back when the text changed.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// Read, transform, and write back when the text changed.
pub fn Fn(
	Target: &Target::Struct,

	Transform: fn(&str, &Path) -> String,
) -> ErrorResultType<Outcome::FormatOutcomeRow> {
	match crate::Rule::Keys::Keep::Fn(&Target.Path) {
		true => {},

		false => return Ok(Outcome::FormatOutcomeRow::Skipped(Target)),
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Each) => Each,

		Err(_) => return Ok(Outcome::FormatOutcomeRow::Skipped(Target)),
	};

	let Done = Transform(Text, &Target.Path);

	match Done == Text {
		true => Ok(Outcome::FormatOutcomeRow::Unchanged(Target)),

		false => {
			crate::Integrity::Guard::Fn(&Target.Path, Text, &Done)
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

			crate::Write::Fn(&Target.Path, Done.as_bytes())?;

			Ok(Outcome::FormatOutcomeRow::Changed(Target))
		},
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
