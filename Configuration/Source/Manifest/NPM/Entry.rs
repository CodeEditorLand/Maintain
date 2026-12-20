//! # Manifest::NPM::Entry: every declared dependency of one package
//!
//! ## Contract
//!
//! - `Fn(File) -> Vec<Struct>`: flatten the four dependency blocks into
//!   `(Group, Name, Version)` declarations.
//! - `Struct`: one declaration with its `Group`, `Name` and `Version`
//!   specifier.
//! - `MUST` read only `dependencies`, `devDependencies`, `optionalDependencies`
//!   and `peerDependencies`, and only string values.
//! - Refuses a non-object block or a non-string value: skipped (mechanism:
//!   `Let_Some` and `as_str` `match`).
//!
//! ## Limits
//!
//! - Does not merge duplicate package names across blocks; both declarations
//!   are reported.
//! - Does not report a key outside the four groups.
//!
//! Because: a pass must visit every declaration and remember which block it
//! came from.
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
