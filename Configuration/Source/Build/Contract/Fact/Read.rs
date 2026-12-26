//! # Build::Contract::Fact::Read: Read a fact table from the store when the legacy store path is enabled and

/// Read a fact table from the store when the legacy store path is enabled and
/// the store exists, else from Rest's generated
/// `Element/Rest/Generated/Fact/<Name>.json` tree.
///
/// # Errors
///
/// Returns the store reader's error, or a message naming the table when the
/// generated file cannot be parsed.
pub fn Fn<T>(
	Store:&Path,

	Name:&str,

	From_Store:fn(&Path) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String>
where
	T: serde::de::DeserializeOwned, {

	if Legacy() && Store.is_file() {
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

	let Path =
		Root.join("Element/Rest/Generated/Fact").join(format!("{Name}.json"));

	match std::fs::read_to_string(&Path) {
		Ok(Text) => {
			serde_json::from_str(&Text)
				.map_err(|Cause| format!("fact tree {Name}: {Cause}"))
		},

		Err(_) => Ok(Vec::new()),
	}
}

use std::path::Path;

use self::Fn as Read;

use crate::Build::Contract::Fact::Legacy::Fn as Legacy;
