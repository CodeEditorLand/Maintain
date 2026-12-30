//! # Script::Build::Marker::Directory::Write: Write the profile marker.

/// Write the profile marker.
pub(crate) fn Fn(At:&Path, Text:&str, DryRun:bool) -> Type<()> {
	println!("marker\twrite\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			Hosted::File::WriteChanged::Fn(At, Text)
				.map_err(|Why| Enum::IO(std::io::Error::other(Why)))?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(At);

			Ok(())
		},
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};
