//! # Knowledge::Placement::Snapshot: copy the store to a sibling snapshot path

/// Copy the store to a sibling snapshot path so it can be read while another
/// process holds the write lock; returns the snapshot path.
pub(in crate::Knowledge::Cycle::Placement) fn Fn(
	Store:&Path,
) -> Result<PathBuf, String> {

	let Name = format!(
		".{}.place-{}.snapshot",

		Store
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_else(|| "store".to_string()),

		std::process::id()
	);

	let At = Store.with_file_name(Name);

	std::fs::copy(Store, &At).map_err(|Cause| {
		format!(
			"placement: cannot snapshot {} to {}: {Cause}",

			Store.display(),

			At.display()
		)
	})?;

	Ok(At)
}

use std::path::{Path, PathBuf};
