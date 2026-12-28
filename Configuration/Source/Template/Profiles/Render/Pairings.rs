//! # Template::Profiles::Render::Pairings: render the resolved pairing manifest

/// Render the resolved route→compiler→config→alias manifest.
///
/// # Errors
///
/// Returns an error when the TOML document cannot be rendered.
pub fn Fn(Profiles:&[Resolved]) -> Result<String, String> {

	let mut Document = DocumentMut::new();

	Document.insert("version", value(1_i64));

	let mut Pairs = Table::new();

	Pairs.set_implicit(true);

	for Profile in Profiles {
		let mut Pair = Table::new();

		Pair.insert("cargo_profile", value(Profile.Cargo_Profile.as_str()));

		Pair.insert(
			"config",

			value(format!(
				".config/land/generated/profiles/{}.toml",

				Profile.Name
			)),
		);

		Pair.insert("alias", value(format!("land-{}", Profile.Name)));

		Pair.insert(
			"check_alias",

			value(format!("land-check-{}", Profile.Name)),
		);

		Pair.insert("package", value(Profile.Alias_Package.as_str()));

		Pair.insert("alias_features", value(Profile.Alias_Features.join(",")));

		Pair.insert("features", value(Profile.Features.join(",")));

		Pair.insert("preset", value(Profile.Preset.as_str()));

		Pair.insert("variant", value(Profile.Variant.as_str()));

		Pairs.insert(&Profile.Name, Item::Table(Pair));
	}

	Document.insert("pair", Item::Table(Pairs));

	Ok(format!("{}\n\n{Document}", Provenance().Hash_Banner()))
}

use toml_edit::{DocumentMut, Item, Table, value};

use super::super::{Provenance, Resolve::Resolved};
