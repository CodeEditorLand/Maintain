//! # Template::Profiles::Render::Aliases: render the Cargo alias table

/// Render the Cargo `[alias]` table that selects each generated profile config.
///
/// # Errors
///
/// Returns an error when the TOML document cannot be rendered.
pub fn Fn(Profiles:&[Resolved]) -> Result<String, String> {

	let mut Document = DocumentMut::new();

	let mut Aliases = Table::new();

	for Profile in Profiles {
		let Features = match Profile.Alias_Features.is_empty() {
			true => String::new(),

			false => {
				format!(" --features {}", Profile.Alias_Features.join(","))
			},
		};

		let Build_Command = format!(
			"--config .config/land/generated/profiles/{}.toml build -p {}{}",

			Profile.Name, Profile.Alias_Package, Features
		);

		Aliases.insert(&format!("land-{}", Profile.Name), value(Build_Command));

		let Check_Command = format!(
			"--config .config/land/generated/profiles/{}.toml check -p {}{}",

			Profile.Name, Profile.Alias_Package, Features
		);

		Aliases.insert(
			&format!("land-check-{}", Profile.Name),

			value(Check_Command),
		);
	}

	Document.insert("alias", Item::Table(Aliases));

	Ok(format!("{}\n\n{Document}", Provenance().Hash_Banner()))
}

use toml_edit::{DocumentMut, Item, Table, value};

use super::super::{Provenance, Resolve::Resolved};
