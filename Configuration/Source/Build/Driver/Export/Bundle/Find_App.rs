//! # Build::Driver::Export::Bundle::Find_App: The first `.app` bundle at or directly inside `Path`.

/// The first `.app` bundle at or directly inside `Path`.
pub(crate) fn Fn(Path:&std::path::Path) -> Option<PathBuf> {

	if Path.extension().and_then(|Each| Each.to_str()) == Some("app")

		&& Path.is_dir()

	{
		return Some(Path.to_path_buf());
	}

	let mut Apps:Vec<PathBuf> = Hosted::Walk::Entries::Fn(Path)
		.into_iter()
		.filter(|Each| {
			Each.extension().and_then(|Each| Each.to_str()) == Some("app")
		})
		.collect();

	Apps.sort();

	Apps.into_iter().next()
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Find_App;
