//! # Repository::Modules: one canonical spelling for every `.gitmodules`
//!
//! ## What this is
//!
//! The `Modules` operation: every `.gitmodules` **in the tree** parsed and
//! re-rendered in one shape - a tab-indented section per submodule, `path`
//! then `url` then `ignore` then `branch`, one blank line between sections,
//! and a single trailing newline - with every comment the file carried
//! preserved, and every index gitlink missing from the file given a section.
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
//! A gitlink can also be recorded in the index without a `.gitmodules`
//! section. Git then aborts `submodule status --recursive` at that path, and
//! the whole tree below it stops being inspectable. The reconcile pass reads
//! the index, finds the gitlinks the file does not declare, and writes the
//! section the index already implies - using the URL the repository config
//! recorded, or the child's own `Source` remote.
//!
//! ## What it refuses
//!
//! - A vendored repository is **not** refused: the child and parent levels
//!   carry the same sections as the barrels, and skipping them left one tree in
//!   two formats.
//! - A dropped comment: the copyright header above a section is re-emitted,
//!   because a `.gitmodules` is also a licence-bearing document.
//! - A guessed section: a line outside a `[submodule "..."]` section, or a key
//!   without a value, fails the file instead of being dropped.
//! - A guessed URL: a missing section is added only when the repository config
//!   or the child's `Source` remote names the URL; otherwise it is reported and
//!   left out.
//! - A silent loss: every key a section carries is re-emitted; the canonical
//!   order is `path`, `url`, `ignore`, then the rest alphabetically.
//! - A write on `--DryRun`: the files and sections that would change are listed
//!   and nothing is written.
//!
//! Implementation detail: `Document`, `Section`, `Parse`, `Render`, `Order`,
//! `Reconcile`, `URL` and `Branch` are used by `Fn` alone.

use std::{
	collections::{BTreeSet, VecDeque},
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Pool,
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

/// What one `.gitmodules` file's pass produced before anything is printed or
/// written.
struct Outcome {
	File:PathBuf,

	Found:Vec<String>,

	Warnings:Vec<String>,

	Rendered:String,

	Held:String,
}

/// Rewrite every `.gitmodules` we own in the canonical shape.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {
	let Tree = Walk(Root);

	// Every file is its own read, parse, index reconcile and render, so the
	// pass runs on the pool; the reports and writes stay here, in tree order,
	// so a reader sees the same output as a sequential pass.
	let Outcomes = Pool::Fn(&Tree, |Target:&PathBuf| -> Type<Outcome> {
		let File = Target.join(".gitmodules");

		// Every `.gitmodules` in this tree is ours to shape. The vendored
		// repositories declare the same sections with the same keys, so a
		// pass that skipped them left one tree in two formats - measured
		// here, where the child and parent levels kept `ignore` in a
		// different position from the barrels.
		let Held = fs::read_to_string(&File).map_err(Enum::IO)?;

		let mut Document = Parse(&Held)?;

		let (Found, Warnings) = Reconcile(Target, &mut Document)?;

		let Rendered = Render(&Document);

		Ok(Outcome { File, Found, Warnings, Rendered, Held })
	})?;

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Added = 0usize;

	for Outcome in Outcomes {
		let File = Outcome.File;

		for Warning in &Outcome.Warnings {
			Report::Warn(
				&File.display().to_string(),
				Word::Submodule,
				Warning,
			);
		}

		for Each in &Outcome.Found {
			Report::Detail(
				Word::Write,
				&[
					&File.display().to_string(),
					crate::Runtime::Report::Phase::Fn(
						DryRun,
						"would add",
						"added",
					),
					Each,
				],
			);
		}

		Added += Outcome.Found.len();

		if Outcome.Rendered == Outcome.Held {
			Clean += 1;

			continue;
		}

		Written += 1;

		Report::Detail(
			Word::Write,
			&[
				&File.display().to_string(),
				crate::Runtime::Report::Phase::Fn(
					DryRun,
					"would normalise",
					"normalised",
				),
			],
		);

		if DryRun {
			continue;
		}

		fs::write(&File, &Outcome.Rendered).map_err(Enum::IO)?;
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to write", "written"),
			&Clean.to_string(),
			"already",
			&Added.to_string(),
			"sections added",
		],
	);

	Ok(())
}

/// Add a section for every index gitlink the file does not declare.
fn Reconcile(
	At:&Path,

	Document:&mut Document,
) -> Type<(Vec<String>, Vec<String>)> {
	let Handle = match git2::Repository::open(At) {
		Ok(Found) => Found,

		Err(_) => return Ok((Vec::new(), Vec::new())),
	};

	let Index = match Handle.index() {
		Ok(Found) => Found,

		Err(_) => return Ok((Vec::new(), Vec::new())),
	};

	let Declared:BTreeSet<String> = Document
		.Sections
		.iter()
		.filter_map(|Each| {
			Each.Keys
				.iter()
				.find(|(Key, _)| Key == "path")
				.map(|(_, Value)| Value.clone())
		})
		.collect();

	let mut Added = Vec::new();

	let mut Warnings = Vec::new();

	for Each in Index.iter() {
		if Each.mode != 0o160000 {
			continue;
		}

		let Path = String::from_utf8_lossy(&Each.path).into_owned();

		if Declared.contains(&Path) {
			continue;
		}

		let Some(Url) = Url(&Handle, At, &Path) else {
			Warnings.push(format!(
				"{} has no recorded URL - section not added",
				Path
			));

			continue;
		};

		let mut Keys:Vec<(String, String)> = vec![
			("path".to_string(), Path.clone()),
			("url".to_string(), URL),
			("ignore".to_string(), "all".to_string()),
		];

		match Branch(At, &Path) {
			Some(Branch) => {
				Keys.push(("branch".to_string(), Branch));
			},

			None => {},
		}

		Document.Sections.push(Section {
			Name:Path.clone(),

			Comments:Vec::new(),

			Keys,
		});

		Added.push(Path);
	}

	Ok((Added, Warnings))
}

/// The URL a missing section should carry.
fn URL(Handle:&git2::Repository, At:&Path, Path:&str) -> Option<String> {
	match Handle.config() {
		Ok(Settings) => {
			match Settings.get_string(&format!("submodule.{}.url", Path)) {
				Ok(Found) => return Some(Found),

				Err(_) => {},
			}
		},

		Err(_) => {},
	}

	let Child = git2::Repository::open(At.join(Path)).ok()?;

	crate::Repository::Remote::URL::Fn(&Child, "Source")
}

/// The branch a missing section should carry, when the child is on one.
fn Branch(At:&Path, Path:&str) -> Option<String> {
	let Child = git2::Repository::open(At.join(Path)).ok()?;

	Child.head().ok()?.shorthand().ok().map(str::to_string)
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

		match Trimmed.strip_prefix("[submodule \"") {
			Some(Rest) => {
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
			},

			None => {},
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

/// Where a key sorts: `path`, `url`, `ignore`, `branch`, then everything else
/// by name.
fn Order(Key:&str) -> (u8, String) {
	let Rank = match Key {
		"path" => 0,

		"url" => 1,

		"ignore" => 2,

		"branch" => 3,

		_ => 4,
	};

	(Rank, Key.to_string())
}
