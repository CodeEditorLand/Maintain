//! # Template::CargoConfig::Project::HotOf: extract the hot-crate tables from an existing config

/// Extract `[profile.dev.package.<hot>]` tables from an existing config.
pub(in crate::Template::CargoConfig) fn Fn(
	Existing:&str,
) -> Result<Option<String>, String> {

	let ExistingDocument = super::super::Compose::Parse::Fn(
		Existing,

		"existing .cargo/config.toml",
	)?;

	let Some(Packages) = ExistingDocument
		.get("profile")
		.and_then(Item::as_table)
		.and_then(|Profile| Profile.get("dev"))
		.and_then(Item::as_table)
		.and_then(|Dev| Dev.get("package"))
		.and_then(Item::as_table)

	else {
		return Ok(None);
	};

	let mut Hot = DocumentMut::new();

	let mut Profile = Table::new();

	let mut Dev = Table::new();

	let mut Package = Table::new();

	Profile.set_implicit(true);

	Dev.set_implicit(true);

	Package.set_implicit(true);

	for (Key, Item) in Packages.iter() {
		if Key == "*" {
			continue;
		}

		Package.insert(Key, Item.clone());
	}

	if Package.is_empty() {
		return Ok(None);
	}

	Dev.insert("package", Item::Table(Package));

	Profile.insert("dev", Item::Table(Dev));

	Hot.insert("profile", Item::Table(Profile));

	Ok(Some(Hot.to_string()))
}

use toml_edit::{DocumentMut, Item, Table};
