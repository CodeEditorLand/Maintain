//! # Gate::Generation::At::Generation_Provenance_Check_At: The generation provenance check at an explicit root: every generated
//!
//! ## Contract
//!
//! - `Fn`: The generation provenance check at an explicit root: every generated
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared contract.

/// The generation provenance check at an explicit root: every generated
/// `.rs`/`.ts`/`.md` output outside `Target/` carries the producer banner;
/// section-spliced authored files are skipped.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	let Ledger = crate::Gate::Generation::Discover::Generation_Read::Fn(LandRoot)?;

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/") || Path.contains("/Target/") {
				continue;
			}

			let Markdown = Path.ends_with(".md");

			let Code = Path.ends_with(".rs") || Path.ends_with(".ts");

			if !Markdown && !Code {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(LandRoot.join(Path)) else {
				continue;
			};

			let Banner = match Markdown {
				true => Hosted::Provenance::Markdown::Fn(&Row.Producer),

				false => Hosted::Provenance::Line::Fn(&Row.Producer),
			};

			if !Text.lines().take(64).any(|Line| Line.trim() == Banner.as_str())
			{
				return Err(format!(
					"generation output `{Path}` ({}) does not carry the `{}` \
					 provenance header",
					Row.ID, Row.Producer
				));
			}
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
