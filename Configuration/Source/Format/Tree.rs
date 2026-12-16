//! # Format::Tree: the files of one tree, each paired with its pass
//!
//! ## What this is
//!
//! The pruned filesystem walk, and the two rules that decide which
//! directories it never enters.
//!
//! ## Why it exists
//!
//! The pass formats what is on disk, not what a repository has recorded: an
//! untracked file is still a file a reader will open, and a formatter that
//! walked the index would leave the tree half-formatted. So the walk is a
//! filesystem walk, and its fences are the three a formatter needs -
//! `.gitignore`, which the tree already uses to say what is not source; the
//! generated and installed directories named below, which no ignore rule
//! covers because they are written inside a checkout that is theirs; and the
//! stamp a generator puts in a file's head, which `Generated` reads. The
//! last fence is the one that is not a list: a projection added by the next
//! ingestion run is excluded because of what it says about itself, not
//! because a path was added here.
//!
//! The descent is pruned, not filtered. A walk that visited `node_modules`
//! and then discarded the entries would still pay for every one of them;
//! measured on this tree that is most of the walk, so the directory itself
//! is refused and its children are never seen.
//!
//! The engine is `prun`'s ignore-backed walk, shared with every other pass in
//! this crate: one parallel worker pool, the tree's own ignore files read
//! before `Keep` is asked, and no second walker to drift from this one.
//!
//! `Dependency/` is deliberately not pruned by name. The wrapper files at
//! `Dependency/<Vendor>/` - the README, the changelog, the licence - are
//! this repository's own and are formatted. Only the fork below the second
//! `Dependency` segment is vendored, and that shape is positional: the fork
//! directories are named after the projects they contain, so no name list
//! can express it. `Vendored` states that rule once, and it is the only
//! place in the crate that knows the shape.
//!
//! `Element/` is walked like any other source directory. It holds the
//! crates and packages this repository owns - the Rust, TypeScript and
//! markup a reader opens - and a formatter that stopped at the submodule
//! boundary would leave every one of them unformatted.
//!
//! A Markdown file is the one path with two targets: the native table
//! normaliser and Prettier, in that order. A table is a rule this crate
//! states and the prose is Prettier's, so both passes run on the same file
//! and neither one owns the whole extension.
//!
//! ## What it refuses
//!
//! - The policy's exclude list: `Policy::Fallback` prunes `Dependency` and
//!   `Documentation` wholesale, which is right for a version pass and wrong for
//!   this one, because the wrapper manifests and the hand-written prose are
//!   ours to format.
//! - A `Model` rule: the projections are not excluded because of the directory
//!   they sit in or the extension they carry, which is what a rule written here
//!   used to do, and what would have left the next projection - written
//!   elsewhere, or as a `.rs` module - in front of the formatter. The file's
//!   own stamp decides, in `Generated`.
//! - A hidden-file rule: the walk reads dotfiles, because `.editorconfig` and
//!   `.prettierrc` are files this pass formats.
//! - A symlink: the walk does not follow one, so a link that points at an
//!   ancestor cannot become an endless tree.
//! - An abort on one unreadable directory: the entry is skipped and the walk
//!   continues, because a formatter that stops at the first unreadable path
//!   formats nothing at all.
//!
//! Implementation detail: `Prune`, `Suffix`, `Keep`, `Suffixed` and
//! `Vendored` are the walk's fences, used only by `Fn`.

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

	// The tree's own ignore files are one of this pass's two fences, so the
	// walk reads them; the other is `Keep`, which is asked per directory.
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
						Path:At.to_path_buf(),
						Kind:Pass,
					});

					match Pass {
						Kind::Enum::Prettier => {
							match (At)
								.extension()
								.and_then(|Each| Each.to_str())
							{
								Some("md") | Some("markdown") => {
									Out.push(Target::Struct {
										Path:At.to_path_buf(),
										Kind:Kind::Enum::Markdown,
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
				Path:At.to_path_buf(),
				Kind:Kind::Enum::Dos2Unix,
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
	let Rest = match At.strip_prefix(Base) {
		Ok(Rest) => Rest,

		Err(_) => return true,
	};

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
