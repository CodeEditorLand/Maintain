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
	Target:&Target::Struct,

	Transform:fn(&str, &Path) -> String,
) -> Type<Outcome::Struct> {
	match crate::Format::Rule::Keys::Keep::Fn(&Target.Path) {
		true => {},

		false => return Ok(Outcome::Struct::Skipped(Target)),
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Each) => Each,

		Err(_) => return Ok(Outcome::Struct::Skipped(Target)),
	};

	let Done = Transform(Text, &Target.Path);

	match Done == Text {
		true => Ok(Outcome::Struct::Unchanged(Target)),

		false => {
			crate::Format::Write::Fn(&Target.Path, Done.as_bytes())?;

			Ok(Outcome::Struct::Changed(Target))
		},
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;

use crate::Format::{Outcome, Target};
