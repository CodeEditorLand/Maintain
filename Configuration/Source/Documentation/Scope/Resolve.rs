//! # Documentation::Scope::Resolve: Every tree a pass covers: the workspace Elements in name order, then the aggregate.
//!
//! ## Contract
//!
//! - `Resolve::Fn`: Every tree a pass covers: the workspace Elements in name
//!   order, then the aggregate; workspace-excluded Element trees are skipped.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Scope`; the parent module owns the shared
//!   contract.

/// Every tree a pass covers: the workspace Elements in name order, then the
/// aggregate.
///
/// `Only` restricts the set by name; an empty list means every tree, and a name
/// that matches nothing is refused rather than silently dropped.
pub fn Fn(
	LandRoot:&Path,
	Only:&[String],
) -> Type<Vec<crate::Documentation::Scope::Struct>> {
	let ElementRoot = LandRoot.join("Element");

	let mut Names:Vec<String> = Vec::new();

	let Excluded =
		crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(LandRoot);

	for Entry in std::fs::read_dir(&ElementRoot)? {
		let Entry = Entry?;

		let Directory = Entry.path();

		match Directory.is_dir() {
			true => {},

			false => continue,
		}

		match Entry.file_name().to_str() {
			Some(Name) => {
				if !crate::Build::Resolution::WorkspaceTopology::Member::Excludes(
					&Excluded,
					&format!("Element/{Name}"),
				) {
					Names.push(Name.to_string());
				}
			},

			None => {},
		}
	}

	Names.sort();

	let mut Targets:Vec<crate::Documentation::Scope::Struct> = Vec::new();

	for Name in Names {
		let Directory = ElementRoot.join(&Name);

		match crate::Documentation::Scope::Covers::Fn(&Directory) {
			true => {
				Targets.push(crate::Documentation::Scope::Struct {
					Name,
					Directory,
				})
			},

			false => {},
		}
	}

	match LandRoot.join(Tree::Path).is_dir() {
		true => {
			Targets.push(crate::Documentation::Scope::Struct {
				Name:"aggregate".to_string(),

				Directory:LandRoot.to_path_buf(),
			})
		},

		false => {},
	}

	match Only.is_empty() {
		true => Ok(Targets),

		false => {
			let mut Chosen:Vec<crate::Documentation::Scope::Struct> =
				Vec::new();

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

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Documentation::Tree;
