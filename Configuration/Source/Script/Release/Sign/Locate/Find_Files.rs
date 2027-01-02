//! # Script::Release::Sign::Locate::Find_Files: every regular file with one of `Extensions` directly inside one of `Directories`, sorted; a missing directory contributes nothing

/// Every regular file with one of `Extensions` directly inside one of
/// `Directories`, sorted; a missing directory contributes nothing.
pub(crate) fn Fn(
	Directories: &[PathBuf],

	Extensions: &[&str],
) -> ErrorResultType<Vec<PathBuf>> {
	let mut Files: Vec<PathBuf> = Vec::new();

	for Directory in Directories {
		let Entries = match fs::read_dir(Directory) {
			Ok(Entries) => Entries,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				continue;
			},

			Err(Cause) => return Err(RuntimeErrorEnum::IO(Cause)),
		};

		for Each in Entries {
			let Entry = Each.map_err(RuntimeErrorEnum::IO)?;

			let At = Entry.path();

			if !At.is_file() {
				continue;
			}

			let Extension = At
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_ascii_lowercase();

			if Extensions
				.iter()
				.any(|Each| Each.eq_ignore_ascii_case(&Extension))
			{
				Files.push(At);
			}
		}
	}

	Files.sort();

	Ok(Files)
}

use std::{fs, path::PathBuf};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
