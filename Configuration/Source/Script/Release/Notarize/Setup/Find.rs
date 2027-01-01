//! # Script::Release::Notarize::Setup::Find: Find the first entry with an `app` extension directly inside one bundle

/// Find the first entry with an `app` extension directly inside one bundle
/// directory.
pub(crate) fn Fn(Bundle:&Path) -> ErrorResultType<Option<PathBuf>> {

	let Entries = match fs::read_dir(Bundle) {
		Ok(Entries) => Entries,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(None);
		},

		Err(Cause) => return Err(RuntimeErrorEnum::IO(Cause)),
	};

	let mut Apps:Vec<PathBuf> = Vec::new();

	for Each in Entries {
		let Entry = Each.map_err(RuntimeErrorEnum::IO)?;

		let At = Entry.path();

		if At.extension().and_then(|Each| Each.to_str()) == Some("app") {
			Apps.push(At);
		}
	}

	Apps.sort();

	Ok(Apps.into_iter().next())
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
