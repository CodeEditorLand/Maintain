//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format/Tree.rs
//=============================================================================//
// Module: Tree
//
// Brief Description: The files of one tree, each paired with its pass.
//
// WHY THIS EXISTS:
// ================
//
// The pass formats what is on disk, not what a repository has recorded: an
// untracked file is still a file a reader will open, and a formatter that
// walked the index would leave the tree half-formatted. So the walk is a
// filesystem walk, and its two fences are the ones a formatter needs -
// `.gitignore`, which the tree already uses to say what is not source, and
// the generated and installed directories named below, which no ignore rule
// covers because they are written inside a checkout that is theirs.
//
// The descent is pruned, not filtered. A walk that visited `node_modules`
// and then discarded the entries would still pay for every one of them;
// measured on this tree that is most of the walk, so the directory itself
// is refused and its children are never seen.
//
// `Dependency/` is deliberately not pruned by name. The wrapper files at
// `Dependency/<Vendor>/` - the README, the changelog, the licence - are
// this repository's own and are formatted. Only the fork below the second
// `Dependency` segment is vendored, and that shape is positional: the fork
// directories are named after the projects they contain, so no name list
// can express it. `Vendored` states that rule once, and it is the only
// place in the crate that knows the shape.
//
// WHAT IT REFUSES:
// ================
//
// - The policy's exclude list: `Variable::Default::Exclude` prunes
//   `Dependency` and `Documentation` wholesale, which is right for a
//   version pass and wrong for this one, because the wrapper manifests and
//   the hand-written prose are ours to format.
// - A hidden-file rule: the walk reads dotfiles, because `.editorconfig`
//   and `.prettierrc` are files this pass formats.
// - A symlink: the walk does not follow one, so a link that points at an
//   ancestor cannot become an endless tree.
// - An abort on one unreadable directory: the entry is skipped and the walk
//   continues, because a formatter that stops at the first unreadable path
//   formats nothing at all.
//=============================================================================//

use std::path::{Component, Path};

use ignore::WalkBuilder;

use crate::Interface::{
	Error::Result,
	Format::{Kind::Kind, Target::Target},
};

use super::Dispatch;

/// The directory names the walk never enters, at any depth.
const Prune:[&str; 21] = [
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
pub fn Fn(LandRoot:&Path) -> Result<Vec<Target>> {
	let Base = LandRoot.to_path_buf();

	let Walk = WalkBuilder::new(LandRoot)
		.hidden(false)
		.follow_links(false)
		.filter_entry(move |Entry| Keep(&Base, Entry.path()))
		.build();

	let mut Found:Vec<Target> = Vec::new();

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
			true => {}
			false => continue,
		}

		let At = Entry.path();

		match Dispatch::Fn(At) {
			Some(Pass) => Found.push(Target {
				Path: At.to_path_buf(),
				Kind: Pass,
			}),

			None => {}
		}

		Found.push(Target {
			Path: At.to_path_buf(),
			Kind: Kind::LineEnding,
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
		.filter_map(|Each| match Each {
			Component::Normal(Name) => {
				Some(Name.to_string_lossy().into_owned())
			}

			_ => None,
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

		let Matches = Each.iter().enumerate().all(|(Index, Name)| {
			Parts[Start + Index] == *Name
		});

		match Matches {
			true => return true,
			false => {}
		}
	}

	false
}

/// Whether `Parts` sits below the fork root of a vendored dependency.
///
/// The shape is `Dependency/<Vendor>/Dependency/<Fork>/...`, so two
/// components named `Dependency` with exactly one between them identify the
/// fork, and only a path that continues past the second one is inside it.
/// The wrapper directory itself is still walked, which is what keeps
/// `Dependency/<Vendor>/README.md` a file this pass formats.
fn Vendored(Parts:&[String]) -> bool {
	for Index in 0..Parts.len() {
		if Parts[Index] != "Dependency" {
			continue;
		}

		if Index + 3 >= Parts.len() {
			continue;
		}

		if Parts[Index + 2] == "Dependency" {
			return true;
		}
	}

	false
}
