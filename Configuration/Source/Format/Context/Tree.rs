//! # Format::Context::Tree: the files of one tree, each paired with its pass
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Type<Vec<Target::Struct>>`: walk `LandRoot` with ignore
//!   files read, prune `Prune::Const` names, `Suffix::Const` suffixes and
//!   `Dependency/<Vendor>/Dependency/<Fork>` paths, skip generated files, add
//!   each file's `Dispatch` pass, a `Markdown` pass for Markdown files, and
//!   `Dos2Unix`, then sort by path.
//! - `MUST` exclude a file whose head carries the generator stamp from every
//!   pass, including `Dos2Unix` (mechanism: `Generated::Fn` early return).
//! - `MUST` prune `node_modules`, `Target`, `Generated`, `bin`, `dist`, `.git`
//!   and the other `Prune::Const` names at any depth (mechanism: `Keep::Fn`
//!   tests the last path segment).
//! - `MUST` read the tree's ignore files and walk dotfiles (mechanism:
//!   `Request.Respect = Respect::Ignore`; no dotfile entry in `Prune::Const`).
//! - Refuses a `Policy::Fallback` exclude list and a `Model` rule (mechanism:
//!   `Prune::Const`, `Suffix::Const`, `Vendored::Fn` and `Generated` decide).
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
//! Implementation detail: `Prune::Const`, `Suffix::Const`, `Keep::Fn`,
//! `Suffixed::Fn` and `Vendored::Fn` are the walk's fences, private helpers of
//! `Fn`.

mod Prune;

mod Suffix;

mod Keep;

mod Suffixed;

mod Vendored;

/// Every file of the tree rooted at `LandRoot`, with its pass, by path.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Target::Struct>> {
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
		|Entry:&Entry| {
			crate::Format::Context::Tree::Keep::Fn(&Base, Entry.Path)
		},
		|Entry:&Entry| {
			Entry.File
				&& crate::Format::Context::Tree::Keep::Fn(&Base, Entry.Path)
		},
	);

	// Every file is one bounded head read and one path classification, so the
	// targets are built on the pool and merged in walk order; the stable sort
	// below keeps a Markdown file's two passes in the order they were pushed.
	let PerFile:Vec<Vec<Target::Struct>> =
		crate::Runtime::Pool::Ordered::Fn::Fn(
			&Walk.Paths,
			|At:&std::path::PathBuf| -> Type<Vec<Target::Struct>> {
				let mut Out:Vec<Target::Struct> = Vec::new();

				// A file that says it is generated is not a target of any pass,
				// not even of the line-ending rule: its bytes are the digest a
				// gate compares, so the run must not touch them. Asked of the
				// file, so a projection this walk has never seen is excluded
				// the same way.
				if Generated::Fn(At) {
					return Ok(Out);
				}

				match Dispatch::Fn(At) {
					Some(Pass) => {
						Out.push(Target::Struct {
							Kind:Pass,
							Path:At.to_path_buf(),
						});

						match Pass {
							Kind::Enum::Prettier => {
								match (At)
									.extension()
									.and_then(|Each| Each.to_str())
								{
									Some("md") | Some("markdown") => {
										Out.push(Target::Struct {
											Kind:Kind::Enum::Markdown,
											Path:At.to_path_buf(),
										});
									},

									_ => {},
								}
							},

							_ => {},
						}
					},

					None => {},
				}

				Out.push(Target::Struct {
					Kind:Kind::Enum::Dos2Unix,
					Path:At.to_path_buf(),
				});

				Ok(Out)
			},
		)?;

	let mut Found:Vec<Target::Struct> = PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Found)
}

use std::path::{Component, Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Context::{Dispatch, Generated},
		Kind,
		Target,
	},
};
