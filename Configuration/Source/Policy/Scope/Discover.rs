//! # Policy::Scope::Discover: the manifests the policy lets a pass see
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Resolved) -> Type<Vec<Struct>>`: returns every manifest
//!   below the policy's roots that the tree shows of itself - tracked, and
//!   untracked but not ignored - sorted by path.
//! - `MUST` return only files named `Cargo.toml`, `package.json` or
//!   `pyproject.toml` under a cleaned policy root, with a Python manifest only
//!   when `requirements.txt` sits in the same directory (mechanism: `Keep::Fn`,
//!   `Classify::Fn`, `Record::Fn`).
//! - `MUST NOT` enter a directory named in `Scope::Exclude` or the vendored
//!   `Dependency` tree unless `Dangerous.Dependents` is set and the path
//!   matches `Dangerous.Repos` (mechanism: `match` in `Fences::Enter`).
//! - `MUST` honour the tree's own ignore files (mechanism: `Respect::Ignore` on
//!   the walk request).
//! - Refuses a `git` index read plus a worktree status pass per repository:
//!   discovery is one pruned walk (mechanism: `Crawl::Fn` with
//!   `Enter`/`Keep::Fn`).
//!
//! ## Limits
//!
//! - Does not name manifests or keep a hand-kept list; the roots come from the
//!   policy and the files from the walk.
//! - Does not follow links or canonicalise paths; a manifest is reached once by
//!   the walk.
//! - Does not read manifest contents.
//!
//! Because: the ignore files already answer what is ignored, without opening
//! every ignored directory.
//!
//! Implementation detail: `Names::Const`, `Fences::WalkFences`, `Enter`,
//! `Keep::Fn`, `Record::Fn`, `Below::Fn`, `IsVendor::Fn`, `Cleaned::Fn`,
//! `Clean::Fn`, `UnderRoots::Fn` and `Classify::Fn` are used by `Fn` alone.

mod Support;

/// Every manifest the policy lets the pass see, sorted by path.
///
/// # Errors
///
/// Returns an error only if the pool fails to map the walk results;
/// `Record::Fn` returns `None` for a path it cannot classify.
pub fn Fn(
	LandRoot: &Path,

	Resolved: &crate::Policy::MaintainPolicy,
) -> ErrorResultType<Vec<ManifestManifest>> {
	let Fences =
		crate::Policy::Scope::Discover::Support::Walk::Fences::WalkFences::Fn(
			Resolved,
		);

	let Roots =
		crate::Policy::Scope::Discover::Support::Path::Cleaned::Fn(Resolved);

	let mut Request = Request::Fn(LandRoot.to_path_buf());

	// A manifest is discovered by existing, and by the tree not saying it is
	// ignored, so the tree's own rules are the fence behind the policy's.
	Request.Respect = Respect::Ignore;

	// The answer is sorted once, below, so the walk does not sort it first.
	Request.Sorted = false;

	let Walked = Crawl::Fn(
		&Request,
		|Each: &Entry| Fences.Enter(Each),
		|Each: &Entry| {
			crate::Policy::Scope::Discover::Support::Walk::Keep::Fn(
				Each, &Roots,
			)
		},
	);

	let mut Found: Vec<ManifestManifest> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Walked.Paths,
		|At: &std::path::PathBuf| {
			Ok::<
				Option<ManifestManifest>,
				::Generator::Runtime::Error::RuntimeErrorEnum,
			>(
				crate::Policy::Scope::Discover::Support::Walk::Record::Fn(
					LandRoot, At,
				),
			)
		},
	)?
	.into_iter()
	.flatten()
	.collect();

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

use std::path::Path;

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};
use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Manifest::{Kind, ManifestManifest};
