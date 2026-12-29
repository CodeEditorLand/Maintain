//! # Derive::DTO::Derive::Surface::Mountain_Sites: Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
//!
//! ## Contract
//!
//! - `Fn`: Read every `(Path, Struct)` serde derive site under Mountain's
//!   Source tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the
//!   shared contract.

/// Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
pub fn Fn(LandRoot:&Path) -> Vec<(String, String)> {
	let Source_Root = LandRoot.join(Mountain_Source_Root);

	let mut Sites = Vec::new();

	let Ok(Derive) =
		Hosted::Regex::Cache::Fn(r"(?s)#\[derive\(([^)]*)\)\]")
	else {
		return Sites;
	};

	let Ok(Serde) =
		Hosted::Regex::Cache::Fn(r"\b(?:Serialize|Deserialize)\b")
	else {
		return Sites;
	};

	let Ok(Skip) = Hosted::Regex::Cache::Fn(
		r"(?s)\A(?:\s+|//[^\n]*|/\*.*?\*/|#\[(?:[^\[\]]|\[[^\]]*\])*\])*",
	) else {
		return Sites;
	};

	let Ok(Item) = Hosted::Regex::Cache::Fn(
		r"(?s)\A(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+(\w+)",
	) else {
		return Sites;
	};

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
			.map(|Each| Hosted::Path::Slash::Fn(&Each.to_string_lossy()))
			.unwrap_or_default();

		let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
			continue;
		};

		for Captures in Derive.captures_iter(&Text) {
			let Some(Full) = Captures.get(0) else {
				continue;
			};

			if !Captures
				.get(1)
				.is_some_and(|Capture| Serde.is_match(Capture.as_str()))
			{
				continue;
			}

			let Rest = &Text[Full.end()..];

			let Some(Skipped) = Skip.find(Rest) else {
				continue;
			};

			if let Some(Found) = Item.captures(&Rest[Skipped.end()..]) {
				if let Some(Name) = Found.get(2) {
					Sites.push((Relative.clone(), Name.as_str().to_string()));
				}
			}
		}
	}

	Sites
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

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
