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
pub fn Fn(File:&File::Struct) -> Vec<crate::Manifest::NPM::Entry::Struct> {

	let mut Out:Vec<crate::Manifest::NPM::Entry::Struct> = Vec::new();

	for Group in crate::Manifest::NPM::Entry::Groups::Const {
		let Block = M!(Let_Some(File.Data.get(Group), Block, {
			continue;
		}));

		let Block = M!(Let_Some(Block.as_object(), Block, {
			continue;
		}));

		for (Name, Version) in Block {
			match Version.as_str() {
				Some(Version) => {
					Out.push(crate::Manifest::NPM::Entry::Struct {
						Group:Group.to_string(),
						Name:Name.clone(),
						Version:Version.to_string(),
					})
				},

				None => {},
			}
		}
	}

	Out
}

use crate::Manifest::NPM::File;
