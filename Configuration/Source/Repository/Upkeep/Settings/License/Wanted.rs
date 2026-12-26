//! # Repository::Upkeep::Settings::License::Wanted: whether a path carries a licence spelling

/// Whether a path carries one of the spellings this pass renames.
pub(crate) fn Fn(At:&Path) -> bool {

	matches!(
		At.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or("")
			.to_ascii_lowercase()
			.as_str(),

		"license.txt" | "license.md"
	)
}

use std::path::Path;
