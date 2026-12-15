//! # Policy::Scope::Discover: the manifests the policy lets a pass see
//!
//! ## What this is
//!
//! The discovery query: every manifest below the policy's roots that the tree
//! shows of itself - tracked, and untracked but not ignored - sorted by path.
//!
//! ## Why it exists
//!
//! Discovery is a query, not a list: a new crate or package joins the pass by
//! existing, so nothing here names a manifest. The query is one pruned walk
//! read through the tree's own ignore files, so build output and installed
//! dependencies are refused at the directory itself and their whole subtrees
//! are never opened.
//!
//! Two questions decide the answer, and the walk asks them at the cheapest
//! point each can be answered. "May this directory be entered" carries the
//! policy's two fences - the names in `scope.exclude` and the vendored tree -
//! and is asked once per directory, before it is opened. "Is this file a
//! manifest" is answered from the file name alone, so an entry that is not a
//! manifest costs three comparisons and no allocation.
//!
//! ## What it refuses
//!
//! - A `git` index read plus a worktree status pass per repository: the status
//!   pass opens every ignored directory to answer a question the ignore files
//!   already answer, which made discovery the slowest part of every verb that
//!   needs the scope.
//! - A hand-kept list: the roots come from the policy and the files from the
//!   walk, so neither can go stale.
//! - A second spelling of one file: the walk never follows a link, so a
//!   manifest is reached exactly once and needs no canonicalising pass.
//!
//! Implementation detail: `Fences`, `Enter`, `Keep`, `Record`, `Below`,
//! `IsVendor`, `Cleaned`, `Clean`, `UnderRoots` and `Classify` are used by `Fn`
//! alone.

use std::path::{Component, Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use crate::{
	Manifest::{Kind, Struct},
	Runtime::Error::Result::Type,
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
	let Fences = Fences::Fn(Resolved);

	let Roots = Cleaned(Resolved);

	let mut Request = Request::Fn(LandRoot.to_path_buf());

	// A manifest is discovered by existing, and by the tree not saying it is
	// ignored, so the tree's own rules are the fence behind the policy's.
	Request.Respect = Respect::Ignore;

	// The answer is sorted once, below, so the walk does not sort it first.
	Request.Sorted = false;

	let Walked = Crawl::Fn(
		&Request,
		|Each:&Entry| Fences.Enter(Each),
		|Each:&Entry| Keep(Each, &Roots),
	);

	let mut Found:Vec<Struct> = crate::Runtime::Pool::Fn(
		&Walked.Paths,
		|At:&std::path::PathBuf| {
			Ok::<Option<Struct>, crate::Runtime::Error::Enum>(Record(
				LandRoot, At,
			))
		},
	)?
	.into_iter()
	.flatten()
	.collect();

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

/// The policy's two fences, prepared once for the whole walk.
struct Fences {
	/// The directory names the policy keeps out of the pass, at any depth.
	Excluded:Vec<String>,

	/// Whether a write may reach into the vendored tree at all.
	Dangerous:bool,

	/// The vendored roots a write may reach, when it may.
	Repos:Vec<String>,
}

impl Fences {
	/// The fences `Resolved` states.
	fn Fn(Resolved:&crate::Policy::Struct) -> Self {
		Self {
			Excluded:Resolved.Scope.Exclude.clone(),

			Dangerous:Resolved.Dangerous.Dependents,

			Repos:Resolved.Dangerous.Repos.clone(),
		}
	}

	/// Whether the walk may enter one directory.
	///
	/// A refused directory is never opened, so this is the only place a
	/// pruned subtree costs anything.
	fn Enter(&self, Each:&Entry) -> bool {
		let Name = Each.Name.to_string_lossy();

		let Excluded =
			self.Excluded.iter().any(|Each| Each.as_str() == Name.as_ref());

		match Excluded {
			false => {},

			// Only the vendored tree itself is re-opened by `dangerous`, and
			// only so the roots below it can be reached. Every other excluded
			// name stays excluded, at any depth, in either policy.
			true => {
				match self.Dangerous && Name.as_ref() == "Dependency" {
					true => {},

					false => return false,
				}
			},
		}

		let Vendored = Each.Relative.components().any(|Part| IsVendor(Part));

		match Vendored {
			false => return true,

			true => {},
		}

		// The fork below `Dependency/` is not ours to walk: with the fence
		// down it is refused outright, and with it up only the roots the
		// policy names are opened.
		match self.Dangerous {
			false => return false,

			true => {},
		}

		match Each.Relative.components().next().map(IsVendor) {
			Some(true) => {},

			// A vendored tree below the root is not one the policy names.
			_ => return false,
		}

		let At = Below(Each.Relative);

		self.Repos.iter().any(|Repository| {
			At == *Repository
				|| At.starts_with(&format!("{}/", Repository))
				|| Repository.starts_with(&format!("{}/", At))
		})
	}
}

/// Whether one reached entry is a manifest the policy's roots admit.
fn Keep(Each:&Entry, Roots:&[String]) -> bool {
	match Each.File {
		false => return false,

		true => {},
	}

	let Name = Each.Name.to_string_lossy();

	match Names.iter().any(|(Candidate, _)| *Candidate == Name.as_ref()) {
		false => return false,

		true => {},
	}

	UnderRoots(&Below(Each.Relative), Roots)
}

/// The manifest `At` declares, when its name and its directory make it one.
fn Record(LandRoot:&Path, At:&Path) -> Option<Struct> {
	let Relative = At.strip_prefix(LandRoot).ok()?;

	let Rel = Below(Relative);

	let Ecosystem = Classify(&Rel)?;

	let Directory = At.parent()?.to_path_buf();

	// A Python manifest is one only when the directory it sits in declares
	// its requirements, which is the rule the policy's Python scope states.
	match Ecosystem == Kind::Enum::Python
		&& !Directory.join("requirements.txt").is_file()
	{
		true => return None,

		false => {},
	}

	let Scope = match Rel.rfind('/') {
		Some(At) => Rel[..At].to_string(),

		None => ".".to_string(),
	};

	Some(Struct {
		Path:At.to_path_buf(),

		Directory,

		Scope,

		Kind:Ecosystem,

		Dependent:Rel.starts_with("Dependency/"),
	})
}

/// A relative path with forward slashes, as the policy spells one.
fn Below(Relative:&Path) -> String {
	let mut Parts:Vec<String> = Vec::new();

	for Each in Relative.components() {
		match Each {
			Component::Normal(Name) => {
				Parts.push(Name.to_string_lossy().into_owned())
			},

			_ => {},
		}
	}

	Parts.join("/")
}

/// Whether one path component names the vendored tree.
fn IsVendor(Part:Component<'_>) -> bool {
	match Part {
		Component::Normal(Word) => Word == "Dependency",

		_ => false,
	}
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
