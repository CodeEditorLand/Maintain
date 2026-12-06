//! # Policy::Scope::Discover: the manifests the policy lets a pass see
//!
//! ## What this is
//!
//! The discovery query: every tracked and untracked-but-not-ignored manifest
//! below the policy's roots, sorted by path.
//!
//! ## Why it exists
//!
//! Discovery is a query, not a list: a new crate or package joins the pass
//! by existing, so nothing here names a manifest. The query is answered by
//! each repository's own index rather than by a filesystem walk, because the
//! index already holds the two sets a maintainer may edit. Build output and
//! installed dependencies are therefore excluded before this module sees
//! them, and a large tree costs one index read instead of a stat per entry.
//!
//! The answer is bounded twice, and both fences are the policy's: directory
//! names in `scope.exclude` prune at any depth, and the vendored tree is the
//! second fence. `Dependency/` is a wrapper this repository owns while the
//! fork below it is not, so discovery closes everywhere under a vendor
//! unless `dangerous.dependents` is set - and then it opens exactly the roots
//! `dangerous.repos` names and nothing beside them.
//!
//! ## What it refuses
//!
//! - A filesystem walk: the index and the status list are the query, so an
//!   ignored directory is never entered and a symlink loop is never walked.
//! - A hand-kept list: the roots come from the policy and the files from the
//!   repositories, so neither can go stale.
//! - A second spelling of one file: a manifest is recorded by its resolved
//!   path, so two repositories that reach the same file report it once.
//!
//! Implementation detail: `Names`, `Files`, `Relative`, `Push`, `Cleaned`,
//! `Clean`, `UnderRoots`, `Descend` and `Classify` are used by `Fn` alone.

use std::{
	collections::BTreeSet,
	path::{Component, Path, PathBuf},
};

use crate::{
	Manifest::{Kind, Struct},
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
};

/// The names a manifest can have, and the ecosystem each one belongs to.
const Names:[(&str, Kind::Enum); 3] = [
	("Cargo.toml", Kind::Enum::Cargo),
	("package.json", Kind::Enum::NPM),
	("pyproject.toml", Kind::Enum::Python),
];

/// Every manifest the policy lets the pass see, sorted by path.
pub fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,
) -> Type<Vec<Struct>> {
	let Roots = Cleaned(Resolved);

	let Tree = crate::Repository::Tree::Fn(LandRoot)?;

	let Groups = Pool::Fn(&Tree, |Target| {
		Repository(LandRoot, Target, &Roots, Resolved)
	})?;

	let mut Found:Vec<Struct> = Vec::new();

	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();

	for Group in Groups {
		for Each in Group {
			match Each.Path.canonicalize() {
				Ok(Real) => {
					match Seen.insert(Real) {
						true => Found.push(Each),

						false => {},
					}
				},

				Err(_) => Found.push(Each),
			}
		}
	}

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

/// The manifests one repository contributes.
fn Repository(
	LandRoot:&Path,

	Target:&crate::Repository::Struct,

	Roots:&[String],

	Resolved:&crate::Policy::Struct,
) -> Type<Vec<Struct>> {
	let mut Found:Vec<Struct> = Vec::new();

	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();

	let Some(At) = Relative(LandRoot, &Target.Path) else {
		return Ok(Found);
	};

	match !At.is_empty() && !Descend(&At, Resolved) {
		true => return Ok(Found),

		false => {},
	}

	for File in Files(&Target.Path)? {
		let Rel = match At.is_empty() {
			true => File,

			false => format!("{}/{}", At, File),
		};

		match !UnderRoots(&Rel, Roots) || !Descend(&Rel, Resolved) {
			true => continue,

			false => {},
		}

		let Some(Ecosystem) = Classify(&Rel) else {
			continue;
		};

		Push(LandRoot, &Rel, Ecosystem, &mut Found, &mut Seen);
	}

	Ok(Found)
}

/// Every tracked and untracked-but-not-ignored path of one repository.
fn Files(At:&Path) -> Type<Vec<String>> {
	let Handle = git2::Repository::open(At).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", At.display(), Cause))
	})?;

	let Index = Handle.index().map_err(|Cause| {
		Enum::Git(format!("index {}: {}", At.display(), Cause))
	})?;

	let mut Out:Vec<String> = Vec::new();

	for Each in Index.iter() {
		match std::str::from_utf8(&Each.path) {
			Ok(Found) => Out.push(Found.to_string()),

			Err(_) => {},
		}
	}

	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Enum::Git(format!("status {}: {}", At.display(), Cause))
	})?;

	for Each in Listed.iter() {
		match Each.status().contains(git2::Status::WT_NEW) {
			true => {
				match Each.path() {
					Ok(Found) => Out.push(Found.to_string()),

					Err(_) => {},
				}
			},

			false => {},
		}
	}

	Ok(Out)
}

/// The path of `At` below `Base`, with forward slashes, or none.
fn Relative(Base:&Path, At:&Path) -> Option<String> {
	let Rest = At.strip_prefix(Base).ok()?;

	let mut Parts:Vec<String> = Vec::new();

	for Each in Rest.components() {
		match Each {
			Component::Normal(Name) => {
				Parts.push(Name.to_string_lossy().into_owned())
			},

			_ => {},
		}
	}

	Some(Parts.join("/"))
}

/// Record one manifest, once, by its resolved path.
fn Push(
	LandRoot:&Path,

	Rel:&str,

	Ecosystem:Kind::Enum,

	Found:&mut Vec<Struct>,

	Seen:&mut BTreeSet<PathBuf>,
) {
	let Full = LandRoot.join(Rel);

	let Directory = match Full.parent() {
		Some(Directory) => Directory.to_path_buf(),

		None => return,
	};

	match Ecosystem == Kind::Enum::Python
		&& !Directory.join("requirements.txt").is_file()
	{
		true => return,

		false => {},
	}

	let Ok(Real) = Full.canonicalize() else {
		return;
	};

	match Seen.insert(Real) {
		true => {},

		false => return,
	}

	let Scope = match Rel.rfind('/') {
		Some(At) => Rel[..At].to_string(),

		None => ".".to_string(),
	};

	Found.push(Struct {
		Path:Full,

		Directory,

		Scope,

		Kind:Ecosystem,

		Dependent:Rel.starts_with("Dependency/"),
	});
}

/// The roots the policy names, cleaned for comparison.
fn Cleaned(Resolved:&crate::Policy::Struct) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Root in Resolved.Scope.Roots.iter().chain(Resolved.Scope.Extra.iter()) {
		Out.push(Clean(Root));
	}

	Out
}

/// A policy root with its `./` prefix and trailing slashes removed.
///
/// `.` names the Land root itself, so it becomes the empty prefix every path
/// is under; leaving it as a literal dot would match nothing.
fn Clean(Root:&str) -> String {
	if Root == "." {
		return String::new();
	}

	let Rest = match Root.strip_prefix("./") {
		Some(Rest) => Rest,

		None => Root,
	};

	Rest.trim_end_matches('/').to_string()
}

/// Whether `Rel` sits under one of the policy's roots.
fn UnderRoots(Rel:&str, Roots:&[String]) -> bool {
	for Root in Roots {
		if Root.is_empty() || Rel == Root {
			return true;
		}

		if Rel.starts_with(&format!("{}/", Root)) {
			return true;
		}
	}

	false
}

/// Whether discovery may enter `Rel`, given the policy's two fences.
fn Descend(Rel:&str, Resolved:&crate::Policy::Struct) -> bool {
	let Segments:Vec<&str> =
		Rel.split('/').filter(|Part| !Part.is_empty()).collect();

	let Name = match Segments.last() {
		Some(Name) => *Name,

		None => return true,
	};

	let Dangerous = Resolved.Dangerous.Dependents;

	let Excluded = Resolved.Scope.Exclude.iter().any(|Each| Each == Name);

	if Excluded && (!Dangerous || Name != "Dependency") {
		return false;
	}

	if !Dangerous {
		return !Segments.contains(&"Dependency");
	}

	if Segments.first() != Some(&"Dependency") {
		return !Segments.contains(&"Dependency");
	}

	Resolved.Dangerous.Repos.iter().any(|Repository| {
		Rel == Repository
			|| Rel.starts_with(&format!("{}/", Repository))
			|| Repository.starts_with(&format!("{}/", Rel))
	})
}

/// Which ecosystem owns the manifest named by `Rel`.
fn Classify(Rel:&str) -> Option<Kind::Enum> {
	let Name = Rel.rsplit('/').next()?;

	for (Candidate, Ecosystem) in Names {
		if Candidate == Name {
			return Some(Ecosystem);
		}
	}

	None
}
