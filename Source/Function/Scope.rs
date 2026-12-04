//=============================================================================//
// File Path: Element/Maintain/Source/Function/Scope.rs
//=============================================================================//
// Module: Scope
//
// Brief Description: The manifests the policy lets the update pass see.
//
// WHY THIS EXISTS:
// ================
//
// Discovery is a query, not a list: a new crate or package joins the pass
// by existing, so nothing here names a manifest. The query is answered by
// each repository's own index rather than by a filesystem walk, because the
// index already holds the two sets a maintainer may edit - the tracked
// paths, and the untracked paths the ignore rules do not hide. Build output
// and installed dependencies are therefore excluded before this module sees
// them, and a tree of a hundred thousand entries costs one index read
// instead of a stat per entry.
//
// The answer is bounded twice, and both fences are the policy's, not this
// module's. Directory names in `scope.exclude` prune at any depth. The
// vendored tree is the second fence: `Dependency/` is a wrapper this
// repository owns, while the fork below it is not, so discovery closes
// everywhere under a vendor unless `dangerous.dependents` is set - and then
// it opens exactly the roots `dangerous.repos` names and nothing beside
// them, so a wrapper manifest is still never rewritten.
//
// WHAT IT REFUSES:
// ================
//
// - A filesystem walk: the index and the status list are the query, so an
//   ignored directory is never entered and a symlink loop is never walked.
// - A hand-kept list: the roots come from the policy and the files from the
//   repositories, so neither can go stale on the next new crate.
// - A second spelling of one file: a manifest is recorded by its resolved
//   path, so two repositories that reach the same file report it once.
//=============================================================================//

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use crate::Interface::{
	Error::{Error, Result},
	Manifest::{Kind::Kind, Manifest::Manifest},
	Policy::Policy,
};

use super::Update::Ecosystem;

/// The names a manifest can have, and the ecosystem each one belongs to.
const Names:[(&str, Kind); 3] = [
	("Cargo.toml", Kind::Cargo),
	("package.json", Kind::NPM),
	("pyproject.toml", Kind::Python),
];

/// Every manifest the policy lets the pass see, sorted by path.
pub fn Fn(LandRoot:&Path, Resolved:&Policy) -> Result<Vec<Manifest>> {
	let Roots = Cleaned(Resolved);

	let mut Found:Vec<Manifest> = Vec::new();
	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();

	for Target in crate::Function::Git::Tree::Fn(LandRoot)? {
		let Some(At) = Relative(LandRoot, &Target.Path) else {
			continue;
		};

		if !At.is_empty() && !Descend(&At, Resolved) {
			continue;
		}

		for File in Files(&Target.Path)? {
			let Rel = match At.is_empty() {
				true => File,

				false => format!("{}/{}", At, File),
			};

			if !UnderRoots(&Rel, &Roots) || !Descend(&Rel, Resolved) {
				continue;
			}

			let Some(Ecosystem) = Classify(&Rel) else {
				continue;
			};

			Push(LandRoot, &Rel, Ecosystem, &mut Found, &mut Seen);
		}
	}

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

/// Print the manifest table one ecosystem covers, and its total.
pub fn Show(
	LandRoot:&Path,
	Resolved:&Policy,
	Only:Option<Kind>,
) -> Result<()> {
	let Found = Ecosystem::Fn(&Fn(LandRoot, Resolved)?, Only);

	for Each in &Found {
		println!(
			"{}\t{}\t{}",
			Label(&Each.Kind),
			Each.Scope,
			Each.Path.display()
		);
	}

	println!("total\t{}", Found.len());

	Ok(())
}

/// Every tracked and untracked-but-not-ignored path of one repository.
fn Files(At:&Path) -> Result<Vec<String>> {
	let Handle = git2::Repository::open(At).map_err(|Cause| {
		Error::Git(format!("open {}: {}", At.display(), Cause))
	})?;

	let Index = Handle.index().map_err(|Cause| {
		Error::Git(format!("index {}: {}", At.display(), Cause))
	})?;

	let mut Out:Vec<String> = Vec::new();

	for Each in Index.iter() {
		match std::str::from_utf8(&Each.path) {
			Ok(Found) => Out.push(Found.to_string()),

			Err(_) => {}
		}
	}

	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Error::Git(format!("status {}: {}", At.display(), Cause))
	})?;

	for Each in Listed.iter() {
		if !Each.status().contains(git2::Status::WT_NEW) {
			continue;
		}

		match Each.path() {
			Ok(Found) => Out.push(Found.to_string()),

			Err(_) => {}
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
			}

			_ => {}
		}
	}

	Some(Parts.join("/"))
}

/// Record one manifest, once, by its resolved path.
fn Push(
	LandRoot:&Path,
	Rel:&str,
	Kind:Kind,
	Found:&mut Vec<Manifest>,
	Seen:&mut BTreeSet<PathBuf>,
) {
	let Full = LandRoot.join(Rel);

	let Dir = match Full.parent() {
		Some(Dir) => Dir.to_path_buf(),

		None => return,
	};

	if Kind == Kind::Python && !Dir.join("requirements.txt").is_file() {
		return;
	}

	let Ok(Real) = Full.canonicalize() else {
		return;
	};

	if !Seen.insert(Real) {
		return;
	}

	let Scope = match Rel.rfind('/') {
		Some(At) => Rel[..At].to_string(),

		None => ".".to_string(),
	};

	Found.push(Manifest {
		Path: Full,
		Dir,
		Scope,
		Kind,
		Dependent: Rel.starts_with("Dependency/"),
	});
}

/// The roots the policy names, cleaned for comparison.
fn Cleaned(Resolved:&Policy) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Root in Resolved
		.Scope
		.Roots
		.iter()
		.chain(Resolved.Scope.Extra.iter())
	{
		Out.push(Clean(Root));
	}

	Out
}

/// A policy root with its `./` prefix and trailing slashes removed.
///
/// `.` names the Land root itself, so it becomes the empty prefix every
/// path is under; leaving it as a literal dot would match nothing.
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
fn Descend(Rel:&str, Resolved:&Policy) -> bool {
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

	Resolved.Dangerous.Repos.iter().any(|Repo| {
		Rel == Repo
			|| Rel.starts_with(&format!("{}/", Repo))
			|| Repo.starts_with(&format!("{}/", Rel))
	})
}

/// Which ecosystem owns the manifest named by `Rel`.
fn Classify(Rel:&str) -> Option<Kind> {
	let Name = match Rel.rsplit('/').next() {
		Some(Name) => Name,

		None => return None,
	};

	for (Candidate, Ecosystem) in Names {
		if Candidate == Name {
			return Some(Ecosystem);
		}
	}

	None
}

/// The word the table prints for one ecosystem.
fn Label(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "cargo",

		Kind::NPM => "npm",

		Kind::Python => "python",
	}
}
