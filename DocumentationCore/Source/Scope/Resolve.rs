//! # DocumentationCore::Scope::Resolve: Every tree a pass covers: the workspace Elements in name order, then the aggregate.
//!
//! ## Contract
//!
//! - `Resolve::Fn`: Every tree a pass covers: the workspace Elements in name
//!   order, then the aggregate; workspace-excluded Element trees are skipped.
//!
//! ## Limits
//!
//! - One leaf of `DocumentationCore::Scope`; the parent module owns the shared
//!   contract.

/// Every tree a pass covers: the workspace Elements in name order, then the
/// aggregate.
///
/// `Only` restricts the set by name; an empty list means every tree, and a name
/// that matches nothing is refused rather than silently dropped.
pub fn Fn(
	LandRoot: &Path,

	Only: &[String],
) -> ErrorResultType<Vec<crate::Scope::DocumentationScope>> {
	let ElementRoot = LandRoot.join("Element");

	// Preserve the missing/unreadable Element directory error; the listing
	// itself comes from the shared workspace Element owner.
	let _ = std::fs::read_dir(&ElementRoot)?;

	let mut Names: Vec<String> =
		Hosted::Workspace::Element_Directories(LandRoot)
			.into_iter()
			.filter_map(|Path| {
				Path.file_name()
					.and_then(|Each| Each.to_str())
					.map(String::from)
			})
			.collect();

	Names.sort();

	let mut Targets: Vec<crate::Scope::DocumentationScope> = Vec::new();

	for Name in Names {
		let Directory = ElementRoot.join(&Name);

		match crate::Scope::Covers::Fn(&Directory) {
			true => {
				Targets
					.push(crate::Scope::DocumentationScope { Name, Directory })
			},

			false => {},
		}
	}

	match LandRoot.join(Tree::Path).is_dir() {
		true => {
			Targets.push(crate::Scope::DocumentationScope {
				Name: "aggregate".to_string(),

				Directory: LandRoot.to_path_buf(),
			})
		},

		false => {},
	}

	match Only.is_empty() {
		true => Ok(Targets),

		false => {
			let mut Chosen: Vec<crate::Scope::DocumentationScope> = Vec::new();

			for Name in Only {
				match Targets.iter().find(|Each| &Each.Name == Name) {
					Some(Target) => Chosen.push(Target.clone()),

					None => {
						return Err(RuntimeErrorEnum::Refused(format!(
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

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Tree;
