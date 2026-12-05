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
//! filesystem walk, and its two fences are the ones a formatter needs -
//! `.gitignore`, which the tree already uses to say what is not source, and
//! the generated and installed directories named below, which no ignore
//! rule covers because they are written inside a checkout that is theirs.
//!
//! The descent is pruned, not filtered. A walk that visited `node_modules`
//! and then discarded the entries would still pay for every one of them;
//! measured on this tree that is most of the walk, so the directory itself
//! is refused and its children are never seen.
//!
//! ## What it refuses
//!
//! - The policy's exclude list: `Policy::Fallback` prunes `Dependency` and
//!   `Documentation` wholesale, which is right for a version pass and wrong for
//!   this one, because the wrapper manifests and the hand-written prose are
//!   ours to format.
//! - A hidden-file rule: the walk reads dotfiles, because `.editorconfig` and
//!   `.prettierrc` are files this pass formats.
//! - A symlink: the walk does not follow one, so a link that points at an
//!   ancestor cannot become an endless tree.
//! - An abort on one unreadable directory: the entry is skipped and the walk
//!   continues, because a formatter that stops at the first unreadable path
//!   formats nothing at all.
//!
//! Implementation detail: `Prune`, `Suffix`, `Keep` and `Suffixed` are the
//! walk's fences, used only by `Fn`.

use std::path::{Component, Path};

use ignore::WalkBuilder;

use crate::{
	Format::{Dispatch, Kind, Target},
	Runtime::Error::Result::Type,
};

/// The directory names the walk never enters, at any depth.
const Prune:[&str; 23] = [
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
	"Element",
	"Dependency",
];

/// The directory suffixes the walk never enters.
///
/// A bare name is too generic for these: `doc`, `debug` and `release` are
/// ordinary words, and only the rustdoc tree and the Tauri codegen cache
/// are generated output. `tauri-codegen-assets` is a whole directory name,
/// so it is listed as a one-segment suffix.
const Suffix:[&[&str]; 5] = [
	&["Documentation", "Rust"],
	&["Documentation", "Rust", "doc"],
	&["Documentation", "Rust", "debug"],
	&["Documentation", "Rust", "release"],
	&["tauri-codegen-assets"],
];

/// Every file of the tree rooted at `LandRoot`, with its pass, by path.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Target::Struct>> {
	let Base = LandRoot.to_path_buf();

	let Walk = WalkBuilder::new(LandRoot)
		.hidden(false)
		.follow_links(false)
		.filter_entry(move |Entry| Keep(&Base, Entry.path()))
		.build();

	let mut Found:Vec<Target::Struct> = Vec::new();

	for Each in Walk {
		let Entry = match Each {
			Ok(Entry) => Entry,
			Err(_) => continue,
		};

		let File = match Entry.file_type() {
			Some(Each) => Each.is_file(),
			None => false,
		};

		match File {
			true => {},
			false => continue,
		}

		let At = Entry.path();

		match Dispatch::Fn(At) {
			Some(Pass) => {
				Found.push(Target::Struct { Path:At.to_path_buf(), Kind:Pass })
			},

			None => {},
		}

		Found.push(Target::Struct {
			Path:At.to_path_buf(),
			Kind:Kind::Enum::Dos2Unix,
		});
	}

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

	true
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
