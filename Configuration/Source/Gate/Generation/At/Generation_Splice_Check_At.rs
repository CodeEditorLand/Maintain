//! # Gate::Generation::At::Generation_Splice_Check_At: The generation splice check at an explicit root: manual code-text splicing
//!
//! ## Contract
//!
//! - `Fn`: The generation splice check at an explicit root: manual code-text splicing
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared contract.

/// The generation splice check at an explicit root: manual code-text splicing
/// (`format!`, `.push_str(`, `.replace(`, `.find(`) is allowlisted only for
/// sources named in the ledger's `SpliceAllow`, every allowlist entry must
/// name a registered generator source, and every other source is refused.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	let Ledger = crate::Gate::Generation::Discover::Generation_Read::Fn(LandRoot)?;

	const Patterns:[&str; 4] =
		["format!(", ".push_str(", ".replace(", ".find("];

	for Allowed in &Ledger.SpliceAllow {
		if !Ledger.Generators.iter().any(|Each| &Each.Source == Allowed) {
			return Err(format!(
				"generation splice allowlist entry `{Allowed}` names no \
				 registered generator source"
			));
		}
	}

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		let At = LandRoot.join(&Row.Source);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Mutated:Vec<&str> = Patterns
			.iter()
			.copied()
			.filter(|Pattern| Text.contains(*Pattern))
			.collect();

		if Mutated.is_empty() {
			continue;
		}

		let Allowlisted =
			Ledger.SpliceAllow.iter().any(|Each| Each == &Row.Source);

		if !Allowlisted {
			return Err(format!(
				"generation source `{}` ({}) splices code text with {}; only \
				 explicitly allowlisted sources may splice",
				Row.Source,
				Row.ID,
				Mutated.join(", ")
			));
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
