//! # Repository::Upkeep::Commit::Save::Record::Pinned: Commit the gitlinks this repository's index moved, and push the branch.

/// Commit the gitlinks this repository's index moved, and push the branch.
///
/// # Errors
///
/// Returns `Enum::Git` when the handle, index, tree, commit or reference
/// fails, and `Enum::IO` when the index copy cannot be written. A push
/// refusal is warned, not returned.
pub(crate) fn Fn(Target:&crate::Repository::Struct) -> Type<String> {
	let Handle = crate::Repository::Read::Locate::Handle::Fn(Target)?;

	let Paths =
		crate::Repository::Upkeep::Commit::Save::Record::Changed::Fn(&Handle)?;

	let Oid = match Paths.is_empty() {
		true => None,

		false => {
			let Tree =
				crate::Repository::Upkeep::Commit::Save::Write::Sparse::Fn(
					&Handle, &Paths, 0,
				)?;

			let Message = format!(
				"pin({}): {} submodule(s)\n\n{}",
				Target.Name,
				Paths.len(),
				Paths
					.iter()
					.map(|Each| format!("- {}", Each))
					.collect::<Vec<_>>()
					.join("\n")
			);

			Some(crate::Repository::Upkeep::Commit::Save::Record::Commit::Fn(
				&Handle, Tree, &Message,
			)?)
		},
	};

	Ok(format!(
		"{}{}",
		(match Oid {
			Some(Oid) => {
				format!(
					"committed {} ({} submodule(s)), ",
					crate::Repository::Read::Walk::Short::Fn(Oid),
					Paths.len()
				)
			},

			None => "no pinned gitlink, ".to_string(),
		}),
		(match crate::Repository::RemoteAccess::Access::Upstream::Fn(&Handle) {
			Some((Remote, Branch)) => {
				let Pushed =
					crate::Repository::Upkeep::Commit::Save::Remote::Push::Fn(
						&Handle, &Remote, &Branch,
					);

				format!(
					"{} {}/{}",
					match Pushed {
						true => "pushed",
						false => "push failed",
					},
					Remote,
					Branch
				)
			},

			None => {
				match crate::Repository::Read::Locate::Current::Fn(&Handle) {
					Some(Branch) => {
						match Handle.find_remote("Source").is_ok() {
							true => {
								let Pushed = crate::Repository::Upkeep::Commit::Save::Remote::Push::Fn(
									&Handle,

									"Source",

									&Branch,
								);

								format!(
									"{} Source/{}",
									match Pushed {
										true => "pushed",
										false => "push failed",
									},
									Branch
								)
							},

							false => {
								Report::Detail(
									Word::Skip,
									&["no upstream and no Source - not pushed"],
								);

								"not pushed".to_string()
							},
						}
					},

					None => {
						Report::Detail(
							Word::Skip,
							&["detached HEAD - not pushed"],
						);

						"not pushed".to_string()
					},
				}
			},
		})
	))
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
