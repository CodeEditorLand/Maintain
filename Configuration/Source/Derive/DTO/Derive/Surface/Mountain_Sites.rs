//! # Derive::DTO::Derive::Surface::Mountain_Sites: Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
//!
//! ## Contract
//!
//! - `Fn`: Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the shared contract.

/// Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
pub fn Fn(LandRoot:&Path) -> Vec<(String, String)> {
	let Source_Root = LandRoot.join(Mountain_Source_Root);

	let Derive =
		Regex::new(r"(?s)#\[derive\(([^)]*)\)\]").expect("derive regex");

	let Serde =
		Regex::new(r"\b(?:Serialize|Deserialize)\b").expect("serde regex");

	let Skip = Regex::new(
		r"(?s)\A(?:\s+|//[^\n]*|/\*.*?\*/|#\[(?:[^\[\]]|\[[^\]]*\])*\])*",
	)
	.expect("skip regex");

	let Item =
		Regex::new(r"(?s)\A(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+(\w+)")
			.expect("item regex");

	let mut Sites = Vec::new();

	for Entry in WalkDir::new(&Source_Root) {
		let Ok(Entry) = Entry else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		if Entry.path().extension().and_then(|Each| Each.to_str()) != Some("rs")
		{
			continue;
		}

		let Relative = Entry
			.path()
			.strip_prefix(LandRoot)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
			continue;
		};

		for Captures in Derive.captures_iter(&Text) {
			let Full = Captures.get(0).expect("derive match");

			if !Serde.is_match(&Captures[1]) {
				continue;
			}

			let Rest = &Text[Full.end()..];

			let Skipped = Skip.find(Rest).expect("skip always matches");

			let Tail = &Rest[Skipped.end()..];

			if let Some(Found) = Item.captures(Tail) {
				Sites.push((Relative.clone(), Found[2].to_string()));
			}
		}
	}

	Sites
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use regex::Regex;

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use walkdir::WalkDir;

use crate::Derive::DTO::Contract::Mountain_Source_Root::Const as Mountain_Source_Root;
