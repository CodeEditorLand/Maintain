//! # Format::Tree: the files of one tree, each paired with its pass
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Type<Vec<Target::Struct>>`: walk `LandRoot` with ignore
//!   files read, prune `Prune` names, `Suffix` suffixes and
//!   `Dependency/<Vendor>/Dependency/<Fork>` paths, skip generated files, add
//!   each file's `Dispatch` pass, a `Markdown` pass for Markdown files, and
//!   `Dos2Unix`, then sort by path.
//! - `MUST` exclude a file whose head carries the generator stamp from every
//!   pass, including `Dos2Unix` (mechanism: `Generated::Fn` early return).
//! - `MUST` prune `node_modules`, `Target`, `Generated`, `bin`, `dist`, `.git`
//!   and the other `Prune` names at any depth (mechanism: `Keep` tests the last
//!   path segment).
//! - `MUST` read the tree's ignore files and walk dotfiles (mechanism:
//!   `Request.Respect = Respect::Ignore`; no dotfile entry in `Prune`).
//! - Refuses a `Policy::Fallback` exclude list and a `Model` rule (mechanism:
//!   `Prune`, `Suffix`, `Vendored` and `Generated` decide).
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
//! Implementation detail: `Prune`, `Suffix`, `Keep`, `Suffixed` and
//! `Vendored` are the walk's fences, private helpers of `Fn`.

use std::path::{Component, Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use crate::{
	Format::{Dispatch, Generated, Kind, Target},
	Runtime::Error::Result::Type,
};

/// The directory names the walk never enters, at any depth.
const Prune:[&str; 22] = [
	"node_modules",

	".git",

	"Target",

	"target",

	"Archive",

	"dist",

	"bin",

	"Generated",

	".generated",

	"gen",

	".turbo",

	".astro",

	".next",

	".swc",

	".parcel-cache",

	".eslintcache",

	".cache",

	".fingerprint",

	"incremental",

	"deps",

	"NODE",

	"tauri.conf.json",
];

/// The directory suffixes the walk never enters.
///
/// A bare name is too generic for these: `doc`, `debug` and `release` are
/// ordinary words, and only the rustdoc tree and the Tauri codegen cache
/// are generated output. `tauri-codegen-assets` is a whole directory name,
/// so it is listed as a one-segment suffix.
const Suffix:[&[&str]; 4] = [
	&["Documentation", "Rust", "doc"],

	&["Documentation", "Rust", "debug"],

	&["Documentation", "Rust", "release"],

	&["tauri-codegen-assets"],
];

/// Every file of the tree rooted at `LandRoot`, with its pass, by path.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Target::Struct>> {

	let Base = LandRoot.to_path_buf();

	let mut Request = Request::Fn(Base.clone());

	// The tree's own ignore files are one of this pass's fences, so the
	// walk reads them; the other is `Keep`, which is asked per entry.
	Request.Respect = Respect::Ignore;

	// The answer is sorted below, so the walk does not pay for a second sort.
	Request.Sorted = false;

	let Walk = Crawl::Fn(
		&Request,

		// `Keep` is asked about the file as well as the directory: a file
		// named `bin` or `target` is as much a build artefact as a directory
		// is.
		|Entry:&Entry| Keep(&Base, Entry.Path),

		|Entry:&Entry| Entry.File && Keep(&Base, Entry.Path),
	);

	// Every file is one bounded head read and one path classification, so the
	// targets are built on the pool and merged in walk order; the stable sort
	// below keeps a Markdown file's two passes in the order they were pushed.
	let PerFile:Vec<Vec<Target::Struct>> = crate::Runtime::Pool::Fn(
		&Walk.Paths,

		|At:&std::path::PathBuf| -> Type<Vec<Target::Struct>> {
			let mut Out:Vec<Target::Struct> = Vec::new();

			// A file that says it is generated is not a target of any pass,
			// not even of the line-ending rule: its bytes are the digest a
			// gate compares, so the run must not touch them. Asked of the
			// file, so a projection this walk has never seen is excluded the
			// same way.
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

/// Whether the walk may enter and record `At`.
fn Keep(Base:&Path, At:&Path) -> bool {

	let Rest = M!(Take_Ok_Or(At.strip_prefix(Base), Rest, _, return true));

	let Parts:Vec<String> = Rest
		.components()
		.filter_map(|Each| {
			match Each {
				Component::Normal(Name) => {
					Some(Name.to_string_lossy().into_owned())
				},

				_ => None,
			}
		})
		.collect();

	let Last = match Parts.last() {
		Some(Last) => Last.as_str(),

		None => return true,
	};

	if Prune.contains(&Last) {
		return false;
	}

	if Suffixed(&Parts) {
		return false;
	}

	!Vendored(&Parts)
}

/// Whether `Parts` ends with one of the generated suffixes.
fn Suffixed(Parts:&[String]) -> bool {

	for Each in Suffix {
		if Parts.len() < Each.len() {
			continue;
		}

		let Start = Parts.len() - Each.len();

		let Matches = Each
			.iter()
			.enumerate()
			.all(|(Index, Name)| Parts[Start + Index] == *Name);

		match Matches {
			true => return true,

			false => {},
		}
	}

	false
}

/// Whether `Parts` is inside `Dependency/<Vendor>/Dependency/<Fork>`.
///
/// The rule is positional, not a name list: the first segment called
/// `Dependency` is the wrapper, the second opens the vendored fork, and a
/// path that continues past the second is inside it. A file sitting at the
/// second segment itself is still the repository's own, so it is kept.
fn Vendored(Parts:&[String]) -> bool {

	let mut Seen = 0usize;

	for (Index, Name) in Parts.iter().enumerate() {
		match Name.as_str() {
			"Dependency" => {
				Seen += 1;

				if Seen == 2 {
					return Index + 1 < Parts.len();
				}
			},

			_ => {},
		}
	}

	false
}
