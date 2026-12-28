//! # Oracle::Origin::Collect: collect every blob path in a Git tree
//!
//! ## Contract
//!
//! - `Fn(Repository, Tree, Prefix, Into) -> Result<(), String>`: collect every
//!   blob path in a tree, recursively.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin`; the parent module owns the shared contract.

/// Collect every blob path in a tree, recursively.
pub(crate) fn Fn(
	Repository:&git2::Repository,

	Tree:&git2::Tree,

	Prefix:&str,

	Into:&mut Vec<String>,
) -> Result<(), String> {

	for Each in Tree.iter() {
		let Name = M!(Take_Ok(Each.name(), It, Cause, {
			return Err(format!("a tree entry name is not UTF-8: {}", Cause));
		}));

		let Path = match Prefix.is_empty() {
			true => Name.to_string(),

			false => format!("{}/{}", Prefix, Name),
		};

		match Each.kind() {
			Some(git2::ObjectType::Blob) => {
				Into.push(Path);
			},

			Some(git2::ObjectType::Tree) => {
				let Inner =
					M!(Take_Ok(Each.to_object(Repository), It, Cause, {
						return Err(Cause.to_string());
					}));

				crate::Oracle::Origin::Collect::Fn(
					Repository,

					&M!(Take_Ok(Inner.into_tree(), It, _, {
						return Err(format!("{}: not a tree", Path));
					})),

					&Path,

					Into,
				)?;
			},

			_ => {},
		}
	}

	Ok(())
}
