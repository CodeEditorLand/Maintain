//! # Manifest::NPM::Entry::List: Every declared dependency of one package, flattened.
//!
//! ## Contract
//!
//! - `List::Fn`: Every declared dependency of one package, flattened.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::NPM::Entry`; the parent module owns the shared
//!   contract.

/// Every declared dependency of one package, flattened.
pub fn Fn(File: &File::NPMFileRow) -> Vec<crate::NPM::Entry::NPMEntryRow> {
	let mut Out: Vec<crate::NPM::Entry::NPMEntryRow> = Vec::new();

	for Group in crate::NPM::Entry::Groups::Const {
		let Block = M!(Let_Some(File.Data.get(Group), Block, {
			continue;
		}));

		let Block = M!(Let_Some(Block.as_object(), Block, {
			continue;
		}));

		for (Name, Version) in Block {
			match Version.as_str() {
				Some(Version) => {
					Out.push(crate::NPM::Entry::NPMEntryRow {
						Group: Group.to_string(),
						Name: Name.clone(),
						Version: Version.to_string(),
					})
				},

				None => {},
			}
		}
	}

	Out
}

use crate::NPM::File;
