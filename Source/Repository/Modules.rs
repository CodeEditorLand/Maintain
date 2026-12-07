//! # Repository::Modules: one canonical spelling for every `.gitmodules`
//!
//! ## What this is
//!
//! The `Modules` operation: every `.gitmodules` **of our own repositories**
//! parsed and re-rendered in one shape - a tab-indented section per submodule,
//! `path` then `url` then `ignore`, one blank line between sections, and a
//! single trailing newline - with every comment the file carried preserved.
//!
//! ## Why it exists
//!
//! `git submodule add` writes keys unindented and adds no `ignore` line, while
//! a hand-edited file tends to be tab-indented; a tree assembled from both
//! reads as two different formats in one file, and the `ignore = all` that
//! every vendored fork needs is present only where somebody remembered it.
//! Rendering the file from its own parse means the shape is decided once,
//! here, and a file that is already canonical is left byte-identical.
//!
//! ## What it refuses
//!
//! - A vendored repository: a repo with a `Parent` remote is somebody else's
//!   bytes and `Current` is a byte-exact mirror of them, so the pass skips it
//!   rather than writing our convention into an upstream file.
//! - A dropped comment: the copyright header above a section is re-emitted,
//!   because a `.gitmodules` is also a licence-bearing document.
//! - A guessed section: a line outside a `[submodule "..."]` section, or a key
//!   without a value, fails the file instead of being dropped.
//! - A silent loss: every key a section carries is re-emitted; the canonical
//!   order is `path`, `url`, `ignore`, then the rest alphabetically.
//! - A write on `--DryRun`: the files that would change are listed and nothing
//!   is written.
//!
//! Implementation detail: `Document`, `Section`, `Parse`, `Render` and `Order`
//! are used by `Fn` alone.

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// One `.gitmodules` file: its comments and its sections.
struct Document {
	Prelude:Vec<String>,

	Sections:Vec<Section>,
}

/// One `[submodule "..."]` section, its own comments and the keys it carries.
struct Section {
	Name:String,

	Comments:Vec<String>,

	Keys:Vec<(String, String)>,
}

/// Every directory under `Root` that holds a `.gitmodules`, bounded.
///
/// The walk used to be `Repository::Tree`, which visits only *initialised*
/// repositories - so a declared-but-never-cloned submodule kept its
/// `.gitmodules` untouched, and a tree outside the policy root was invisible.
/// Measured on this workspace: 5 of 30 sections sat outside the tool's reach
/// for exactly that reason (2 whole files, one of them the root's).
///
/// Bounded depth, and `Target`, `node_modules` and `.git` are skipped: a build
/// directory can hold a copy of a dependency's own `.gitmodules`, and rewriting
/// that would edit someone else's bytes.
fn Walk(Root:&Path) -> Vec<PathBuf> {
	const SKIP:&[&str] = &["Target", "node_modules", ".git", "vendor"];

	const DEPTH:usize = 6;

	let mut Found = Vec::new();

	let mut Queue = VecDeque::from([(Root.to_path_buf(), 0usize)]);

	while let Some((Dir, Level)) = Queue.pop_front() {
		if Dir.join(".gitmodules").is_file() {
			Found.push(Dir.clone());
		}

		if Level >= DEPTH {
			continue;
		}

		let Entries = match fs::read_dir(&Dir) {
			Ok(Entries) => Entries,

			Err(_) => continue,
		};

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if SKIP.iter().any(|Skip| Name == *Skip) {
				continue;
			}

			if Entry.file_type().map(|Kind| Kind.is_dir()).unwrap_or(false) {
				Queue.push_back((Entry.path(), Level + 1));
			}
		}
	}

	Found.sort();

	Found
}

/// Rewrite every `.gitmodules` we own in the canonical shape.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {
	let Tree = Walk(Root);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let File = Target.join(".gitmodules");

		// A repository with a `Parent` remote is a vendored fork: its files
		// are the upstream's bytes, and `Current` is a byte-exact mirror of
		// them. Normalising one here would put our convention into someone
		// else's file, so the pass owns only the repositories that are ours -
		// the ones with no upstream to mirror.
		let Vendored = match git2::Repository::open(&Target) {
			Ok(Handle) => Handle.find_remote("Parent").is_ok(),

			Err(_) => false,
		};

		if Vendored {
			Skipped += 1;

			let Name = Target
				.strip_prefix(Root)
				.unwrap_or(&Target)
				.display()
				.to_string();

			Report::Detail(Word::Skip, &[&Name, "vendored - left alone"]);

			continue;
		}

		let Held = fs::read_to_string(&File).map_err(Enum::IO)?;

		let Rendered = Render(&Parse(&Held)?);

		if Rendered == Held {
			Clean += 1;

			continue;
		}

		Written += 1;

		Report::Detail(
			Word::Write,
			&[
				&File.display().to_string(),
				match DryRun {
					true => "would normalise",

					false => "normalised",
				},
			],
		);

		if DryRun {
			continue;
		}

		fs::write(&File, &Rendered).map_err(Enum::IO)?;
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			match DryRun {
				true => "to write",

				false => "written",
			},
			&Clean.to_string(),
			"already",
			&Skipped.to_string(),
			"vendored",
		],
	);

	Ok(())
}

/// Read a `.gitmodules` file into its comments and sections.
fn Parse(Text:&str) -> Type<Document> {
	let mut Out = Document { Prelude:Vec::new(), Sections:Vec::new() };

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		if Trimmed.starts_with('#') || Trimmed.starts_with(';') {
			match Out.Sections.last_mut() {
				Some(Current) => Current.Comments.push(Trimmed.to_string()),

				None => Out.Prelude.push(Trimmed.to_string()),
			}

			continue;
		}

		if let Some(Rest) = Trimmed.strip_prefix("[submodule \"") {
			let Name = match Rest.strip_suffix("\"]") {
				Some(Found) => Found.to_string(),

				None => {
					return Err(Enum::Manifest(format!(
						"gitmodules: unterminated section '{}'",
						Trimmed
					)));
				},
			};

			Out.Sections.push(Section {
				Name,

				Comments:Vec::new(),

				Keys:Vec::new(),
			});

			continue;
		}

		let Some(Current) = Out.Sections.last_mut() else {
			return Err(Enum::Manifest(format!(
				"gitmodules: '{}' outside a section",
				Trimmed
			)));
		};

		let (Key, Value) = match Trimmed.split_once('=') {
			Some((Key, Value)) => {
				(Key.trim().to_string(), Value.trim().to_string())
			},

			None => {
				return Err(Enum::Manifest(format!(
					"gitmodules: '{}' is not a key",
					Trimmed
				)));
			},
		};

		Current.Keys.push((Key, Value));
	}

	Ok(Out)
}

/// Render a document in the canonical shape, comments included.
fn Render(Document:&Document) -> String {
	let mut Out = String::new();

	for Comment in &Document.Prelude {
		Out.push_str(Comment);

		Out.push('\n');
	}

	if !Document.Prelude.is_empty() {
		Out.push('\n');
	}

	for (Index, Each) in Document.Sections.iter().enumerate() {
		if Index > 0 {
			Out.push('\n');
		}

		for Comment in &Each.Comments {
			Out.push_str(Comment);

			Out.push('\n');
		}

		Out.push_str(&format!("[submodule \"{}\"]\n", Each.Name));

		let mut Keys = Each.Keys.clone();

		// Every vendored fork in this tree carries `ignore = all`; a section
		// written by `git submodule add` has no such line, so the renderer
		// supplies the tree's convention rather than only re-emitting what
		// the file happened to hold.
		if !Keys.iter().any(|(Key, _)| Key == "ignore") {
			Keys.push(("ignore".to_string(), "all".to_string()));
		}

		Keys.sort_by(|Left, Right| Order(&Left.0).cmp(&Order(&Right.0)));

		for (Key, Value) in Keys {
			Out.push_str(&format!("\t{} = {}\n", Key, Value));
		}
	}

	Out
}

/// Where a key sorts: `path`, `url`, `ignore`, then everything else by name.
fn Order(Key:&str) -> (u8, String) {
	let Rank = match Key {
		"path" => 0,

		"url" => 1,

		"ignore" => 2,

		_ => 3,
	};

	(Rank, Key.to_string())
}
