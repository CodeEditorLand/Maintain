//! # Build::Facts: read a fact table from the store or Rest's generated tree
//!
//! ## Contract
//!
//! - `Read<T>(Store, Name, From_Store)`: when `Store` (`Knowledge.redb`)
//!   exists, reads the rows through `From_Store` (the store reader); when the
//!   store file is absent, reads
//!   `<LandRoot>/Element/Rest/Generated/Facts/<Name>.json` (written by Rest's
//!   `Server::Fact` via `FactTable::Tree`, R17) into `Vec<T>`.
//! - `MUST` return an empty row set when the generated file is missing.
//! - The Land root is derived from the store path (`Target/Knowledge.redb` ->
//!   `..` -> `..`), so callers pass only the store path.
//!
//! ## Limits
//!
//! - A malformed generated file is an error naming the table; it is never
//!   silently read as empty.
//! - `Workaround` rows have no generated table; they read as empty without the
//!   store (their defaults are empty).

use std::path::Path;

/// Read a fact table from the store when it exists, else from Rest's
/// generated `Element/Rest/Generated/Facts/<Name>.json` tree.
///
/// # Errors
///
/// Returns the store reader's error, or a message naming the table when the
/// generated file cannot be parsed.
pub fn Read<T>(
	Store:&Path,
	Name:&str,
	From_Store:fn(&Path) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String>
where
	T: serde::de::DeserializeOwned,
{
	if Store.is_file() {
		return From_Store(Store);
	}

	let Root = Store
		.parent()
		.and_then(|Each| Each.parent())
		.map(|Each| Each.to_path_buf());

	let Root = match Root {
		Some(Root) => Root,

		None => return Ok(Vec::new()),
	};

	let Path = Root
		.join("Element/Rest/Generated/Facts")
		.join(format!("{Name}.json"));

	match std::fs::read_to_string(&Path) {
		Ok(Text) => serde_json::from_str(&Text)
			.map_err(|Cause| format!("fact tree {Name}: {Cause}")),

		Err(_) => Ok(Vec::new()),
	}
}
