//! # Intake::File::Walk: collect every regular file under a path
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Path:&Path, Into:&mut Vec<(String, String)>) ->
//!   Result<()>`: collect every regular file under `Path` as (relative name,
//!   digest).
//!
//! ## Limits
//!
//! - One leaf of `Intake::File`; the parent module owns the shared contract.

/// Collect every regular file under `Path` as (relative name, digest).
pub(crate) fn Fn(
	Root:&Path,

	Path:&Path,

	Into:&mut Vec<(String, String)>,
) -> Result<()> {

	let Metadata = match fs::symlink_metadata(Path) {
		Ok(It) => It,

		Err(Cause) => {
			return Err(format!("{}: {}", Path.display(), Cause));
		},
	};

	match Metadata.file_type().is_symlink() {
		true => {
			return Err(format!(
				"{}: a generator source may not be a symlink",

				Path.display()
			));
		},

		false => {},
	}

	match Metadata.is_dir() {
		true => {
			let Entries = match fs::read_dir(Path) {
				Ok(It) => It,

				Err(Cause) => {
					return Err(format!("{}: {}", Path.display(), Cause));
				},
			};

			for Each in Entries {
				super::Walk::Fn(
					Root,

					&(match Each {
						Ok(It) => It,

						Err(Cause) => {
							return Err(Cause.to_string());
						},
					})
					.path(),

					Into,
				)?;
			}

			Ok(())
		},

		false => {
			let Name = match Path.strip_prefix(Root) {
				Ok(It) => It,

				Err(_) => Path,
			};

			let Name = match Name.to_str() {
				Some(It) => Hosted::Path::Slash::Fn(It),

				None => {
					return Err(format!(
						"{}: a generator path is not UTF-8",

						Path.display()
					));
				},
			};

			Into.push((
				Name,

				crate::Codec::Hash::Fn(
					&(match fs::read(Path) {
						Ok(It) => It,

						Err(Cause) => {
							return Err(format!(
								"{}: {}",

								Path.display(),

								Cause
							));
						},
					}),
				),
			));

			Ok(())
		},
	}
}

use std::{fs, path::Path};

use crate::Contract::Result::ContractResultType as Result;
