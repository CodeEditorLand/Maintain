//! # Repository::Upkeep::Commit::Save::Record::Changed: The gitlink paths whose index entry differs from HEAD's tree.

/// The gitlink paths whose index entry differs from HEAD's tree.
pub fn Fn(Handle:&git2::Repository) -> ErrorResultType<Vec<String>> {

	let Head = Handle.head().ok().and_then(|Each| Each.peel_to_tree().ok());

	let Index = Handle
		.index()
		.map_err(|Cause| RuntimeErrorEnum::Git(format!("index: {}", Cause)))?;

	let mut Paths = Vec::new();

	for Each in Index.iter() {
		if Each.mode != 0o160000 {
			continue;
		}

		let Path = String::from_utf8_lossy(&Each.path).into_owned();

		let Old = match &Head {
			Some(Tree) => {
				Tree.get_path(Path::new(&Path)).ok().map(|Entry| Entry.id())
			},

			None => None,
		};

		if Old != Some(Each.id) {
			Paths.push(Path);
		}
	}

	Ok(Paths)
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
