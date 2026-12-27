//! # Derive::Implementation::Surface::Roots: Keep only surface-root entries, dropping submodule leaves nested under a sibling `.rs` entry.
//!
//! ## Contract
//!
//! - `Fn`: From sorted `<Family>/<relative-stem>` entries, keep an entry when
//!   no ancestor directory of its stem is itself an entry.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the
//!   shared contract.

/// Keep only surface-root entries, dropping submodule leaves nested under a
/// sibling `.rs` entry.
pub(crate) fn Fn(Family:&str, All:&[String]) -> Vec<String> {
	let Set:BBTreeSet<&str> =
		All.iter().map(|Each| Each.as_str()).collect();

	let Prefix = format!("{Family}/");

	let mut Out:Vec<String> = Vec::new();

	for Each in All {
		let Stem = Each.strip_prefix(&Prefix).unwrap_or(Each.as_str());

		let Parts:Vec<&str> = Stem.split('/').collect();

		let mut Nested = false;

		let mut Ancestor = String::from(Family);

		for Part in &Parts[..Parts.len().saturating_sub(1)] {
			Ancestor.push('/');

			Ancestor.push_str(Part);

			if Set.contains(Ancestor.as_str()) {
				Nested = true;

				break;
			}
		}

		if !Nested {
			Out.push(Each.clone());
		}
	}

	Out
}

use bbtree::unsync::BBTreeSet;
