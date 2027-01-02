//! # Format::Context::Tree: the files of one tree, each paired with its pass
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Type<Vec<Target::Struct>>`: walk `LandRoot` with ignore
//!   files read, prune `Exclusion::Prune::Fn` names, `Exclusion::Suffix::Fn`
//!   suffixes and `Exclusion::Vendored::Fn`
//!   `Dependency/<Vendor>/Dependency/<Fork>` paths, skip generated files, add
//!   the `Dispatch` owned pass and every pass row of `Kind::Pass::Rows` whose
//!   `Pairing` adds it (the `Markdown` row beside `md`/`markdown`, the
//!   `Dos2Unix` row for every file), then sort by path.
//! - `MUST` derive the paired passes from the pass declaration rows rather than
//!   naming a pass here (mechanism: the `Kind::Pass::Rows` loop over `Pairing`).
//! - `MUST` exclude a file whose head carries the generator stamp from every
//!   pass, including `Dos2Unix` (mechanism: `Generated::Fn` early return).
//! - `MUST` prune `node_modules`, `Target`, `Generated`, `bin`, `dist`, `.git`
//!   and the other `Exclusion::Prune::Fn` names at any depth (mechanism:
//!   `Keep::Fn` tests the last path segment against the one exclusion
//!   descriptor).
//! - `MUST` read the tree's ignore files and walk dotfiles (mechanism:
//!   `Request.Respect = Respect::Ignore`; no dotfile entry in
//!   `Exclusion::Prune`).
//! - Refuses a `Policy::Fallback` exclude list and a `Model` rule (mechanism:
//!   `Exclusion::Prune`, `Exclusion::Suffix`, `Exclusion::Vendored` and
//!   `Generated` decide).
//!
//! ## Limits
//!
//! - Does not follow symlinks; a link to an ancestor cannot become an endless
//!   tree.
//! - Does not abort on one unreadable directory; the entry is skipped and the
//!   walk continues.
//! - Does not prune `Dependency/` by name; only the second `Dependency` segment
//!   and below are treated as vendored.
//! - Does not treat `Element/` specially; it is walked like any other source
//!   directory.
//! - Does not exclude projections by directory or extension; the file's own
//!   stamp decides.
//!
//! Because: the pass formats what is on disk, not what a repository has
//! recorded, and pruning at descent avoids paying for ignored subtrees.
//!
//! Implementation detail: `Keep::Fn` is the walk's one fence; its name, suffix
//! and vendored predicates delegate to `Format::Exclusion`.

mod Keep;

/// Every file of the tree rooted at `LandRoot`, with its pass, by path.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Vec<Target::Struct>> {
	let Base = LandRoot.to_path_buf();

	let mut Request = Request::Fn(Base.clone());

	// The tree's own ignore files are one of this pass's fences, so the
	// walk reads them; the other is `Keep::Fn`, which is asked per entry.
	Request.Respect = Respect::Ignore;

	// The answer is sorted below, so the walk does not pay for a second sort.
	Request.Sorted = false;

	let Walk = Crawl::Fn(
		&Request,
		// `Keep::Fn` is asked about the file as well as the directory: a file
		// named `bin` or `target` is as much a build artefact as a directory
		// is.
		|Entry: &Entry| crate::Context::Tree::Keep::Fn(&Base, Entry.Path),
		|Entry: &Entry| {
			Entry.File && crate::Context::Tree::Keep::Fn(&Base, Entry.Path)
		},
	);

	// Every file is one bounded head read and one path classification, so the
	// targets are built on the pool and merged in walk order; the stable sort
	// below keeps a file's passes in the order the rows pair them.
	let PerFile: Vec<Vec<Target::Struct>> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Walk.Paths,
		|At: &std::path::PathBuf| -> ErrorResultType<Vec<Target::Struct>> {
			let mut Out: Vec<Target::Struct> = Vec::new();

			// A file that says it is generated is not a target of any pass,
			// not even of the line-ending rule: its bytes are the digest a
			// gate compares, so the run must not touch them. Asked of the
			// file, so a projection this walk has never seen is excluded
			// the same way.
			if Generated::Fn(At) {
				return Ok(Out);
			}

			let Owner = Dispatch::Fn(At);

			let Extension = At.extension().and_then(|Each| Each.to_str());

			// Every paired pass is declared beside its row: the line-ending pass
			// pairs with every file and the Markdown table pass pairs beside the
			// owning pass when the raw extension is `md` or `markdown` (the exact
			// match the walk has always used, so `.MD` takes Prettier and the
			// line-ending pass only).
			for Row in crate::Kind::Pass::Rows {
				let Wanted = match &Row.Pairing {
					crate::Kind::Pass::Pairing::Owned => match Owner {
						Some(Pass) => Pass == Row.Kind,

						None => false,
					},

					crate::Kind::Pass::Pairing::EveryFile => true,

					crate::Kind::Pass::Pairing::Beside(Extensions) => {
						match (Owner.is_some(), Extension) {
							(true, Some(Name)) => {
								Extensions.iter().any(|Each| *Each == Name)
							},

							_ => false,
						}
					},
				};

				if Wanted {
					Out.push(Target::Struct {
						Kind: Row.Kind,
						Path: At.to_path_buf(),
					});
				}
			}

			Ok(Out)
		},
	)?;

	let mut Found: Vec<Target::Struct> =
		PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

use std::path::Path;

use prun::{
	Crawl,
	Crawl::{
		Entry::Struct as Entry,
		Request::{Respect, Struct as Request},
	},
};
use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Context::{Dispatch, Generated},
	Target,
};
