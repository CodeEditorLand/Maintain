//! # Manifest::NPM::Entry: every declared dependency of one package
//!
//! ## What this is
//!
//! The four dependency blocks of a `package.json` flattened into one list of
//! declarations, each carrying the block it came from.
//!
//! ## Why it exists
//!
//! A pass has to visit every declaration the file makes, not only the
//! runtime ones, and it has to remember which block each came from because
//! moving a package between blocks changes the install graph. Flattening
//! here means the caller iterates one list instead of four maps.
//!
//! ## What it refuses
//!
//! - A fifth block: the four names are the complete set a `package.json` may
//!   declare, and a key outside them is not read.
//! - A non-string value: a nested object or a number is skipped, because it is
//!   not a specifier the writer could replace.
//! - A merged name: two blocks may declare the same package, and both are
//!   reported.
//!
//! Implementation detail: `Groups` is used by `Fn` alone.

use crate::Manifest::NPM::File;

/// The dependency blocks a `package.json` may declare.
const Groups:[&str; 4] = [
	"dependencies",
	"devDependencies",
	"optionalDependencies",
	"peerDependencies",
];

/// Every declared dependency of one package, flattened.
pub fn Fn(File:&File::Struct) -> Vec<Struct> {
	let mut Out:Vec<Struct> = Vec::new();

	for Group in Groups {
		let Block = M!(Let_Some(File.Data.get(Group), Block, {
			continue;
		}));

		let Block = M!(Let_Some(Block.as_object(), Block, {
			continue;
		}));

		for (Name, Version) in Block {
			match Version.as_str() {
				Some(Version) => {
					Out.push(Struct {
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

/// One dependency declaration of a `package.json`.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The dependency block the entry sits in.
	pub Group:String,

	/// The package name, as the key of the declaration.
	pub Name:String,

	/// The specifier string the declaration names.
	pub Version:String,
}
