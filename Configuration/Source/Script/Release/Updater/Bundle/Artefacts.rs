//! # Script::Release::Updater::Bundle::Artefacts: The host's updater artefacts below one bundle root, sorted.

/// The host's updater artefacts below one bundle root, sorted.
pub(crate) fn Fn(Bundle:&Path) -> ErrorResultType<Vec<PathBuf>> {

	let mut Files:Vec<PathBuf> = Vec::new();

	for (Subdirectory, Extensions) in [
		("macos", &["gz"][..]),

		("nsis", &["exe"][..]),

		("msi", &["msi"][..]),

		("appimage", &["appimage"][..]),

		("deb", &["deb"][..]),

		("rpm", &["rpm"][..]),
	] {
		let Directory = Bundle.join(Subdirectory);

		let Entries = match fs::read_dir(&Directory) {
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

			let Name = At
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			let Extension = At
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_ascii_lowercase();

			if match Subdirectory {
				"macos" => Name.ends_with(".app.tar.gz"),

				_ => {
					Extensions
						.iter()
						.any(|Each| Each.eq_ignore_ascii_case(&Extension))
				},
			} {
				Files.push(At);
			}
		}
	}

	Files.sort();

	Ok(Files)
}

use std::{
	fs,
	path::{
		Path,
		PathBuf,
	},
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
