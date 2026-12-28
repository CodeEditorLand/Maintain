//! # Template::Profiles::Render::Profile: render one self-contained Cargo config

/// Render one route profile's Cargo config.
///
/// # Errors
///
/// Returns an error when the TOML document cannot be rendered.
pub fn Fn(Profile:&Resolved) -> Result<String, String> {

	let mut Document = DocumentMut::new();

	let mut Build = Table::new();

	Build.insert("profile", value(Profile.Cargo_Profile.as_str()));

	Document.insert("build", Item::Table(Build));

	let mut Environment = Table::new();

	let mut Keys:Vec<&String> = Profile.Environment.keys().collect();

	Keys.sort();

	for Key in Keys {
		Environment.insert(Key, value(Profile.Environment[Key].as_str()));
	}

	Document.insert("env", Item::Table(Environment));

	let Host_Note = match Profile.ExtensionHost.as_str() {
		"GroveWASM" => {
			"# Extension host: GroveWASM (experimental/unavailable: no runnable Grove host is launched; extensions disabled)\n"
		},

		_ => "",
	};

	let Header = format!(
		"{}\n\
		 # Route profile: {}\n\
		 # Compiler profile: {}\n\
		 # Cargo features are supplied by the generated alias.\n\
		 # Shell environment wins over [env] unless a key uses force = true.\n\
		 {Host_Note}\n",
		Provenance().Hash_Banner(),

		Profile.Name,

		Profile.Cargo_Profile,
	);

	Ok(format!("{Header}{Document}"))
}

use toml_edit::{DocumentMut, Item, Table, value};

use super::super::{Provenance, Resolve::Resolved};
