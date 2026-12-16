//! # Documentation::Scope: which trees a pass covers
//!
//! ## What this is
//!
//! One `Element` directory listing turned into the list of targets: every
//! Element that carries both a `Cargo.toml` and a `Documentation/Rust`
//! directory, then the workspace aggregate.
//!
//! ## Why it exists
//!
//! A render that discovers its own targets cannot be reviewed before it runs,
//! and a target list kept in a second file drifts from the tree. Deriving the
//! list from the two paths that must both exist means an Element is in scope
//! exactly when a render could write its tree, and the TypeScript Elements -
//! which carry no manifest - drop out without being named.
//!
//! ## What it refuses
//!
//! - A hard-coded Element list: the tree answers, not a table.
//! - An Element with no `Documentation/Rust`: a render would write into the
//!   crate root, so the Element is skipped rather than guessed at.
//! - A recursive walk: this is one directory listing, and the aggregate is one
//!   path.
//!
//! Implementation detail: `Covers` is used by `Fn` alone.

use std::path::{Path, PathBuf};

use crate::{
	Documentation::Tree,
	Runtime::Error::{Enum, Result::Type},
};

/// One rustdoc tree a pass covers.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The Element's name, or `aggregate` for the workspace tree.
	pub Name:String,

	/// The directory cargo runs in.
	pub Directory:PathBuf,
}

/// Every tree a pass covers: the Elements in name order, then the aggregate.
///
/// `Only` restricts the set by name; an empty list means every tree, and a name
/// that matches nothing is refused rather than silently dropped.
pub fn Fn(LandRoot:&Path, Only:&[String]) -> Type<Vec<Struct>> {
	let ElementRoot = LandRoot.join("Element");

	let mut Names:Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&ElementRoot)? {
		let Entry = Entry?;

		let Directory = Entry.path();

		match Directory.is_dir() {
			true => {},

			false => continue,
		}

		match Entry.file_name().to_str() {
			Some(Name) => Names.push(Name.to_string()),

			None => {},
		}
	}

	Names.sort();

	let mut Targets:Vec<Struct> = Vec::new();

	for Name in Names {
		let Directory = ElementRoot.join(&Name);

		match Covers(&Directory) {
			true => Targets.push(Struct { Name, Directory }),

			false => {},
		}
	}

	match LandRoot.join(Tree::Path).is_dir() {
		true => {
			Targets.push(Struct {
				Name:"aggregate".to_string(),

				Directory:LandRoot.to_path_buf(),
			})
		},

		false => {},
	}

	match Only.is_empty() {
		true => Ok(Targets),

		false => {
			let mut Chosen:Vec<Struct> = Vec::new();

			for Name in Only {
				match Targets.iter().find(|Each| &Each.Name == Name) {
					Some(Target) => Chosen.push(Target.clone()),

					None => {
						return Err(Enum::Refused(format!(
							"documentation: no tree named {}",
							Name
						)));
					},
				}
			}

			Ok(Chosen)
		},
	}
}

/// Whether one directory carries both paths a render needs.
fn Covers(Directory:&Path) -> bool {
	Directory.join("Cargo.toml").is_file()
		&& Directory.join(Tree::Path).is_dir()
}
