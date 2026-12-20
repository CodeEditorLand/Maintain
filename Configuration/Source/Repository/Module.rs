//! # Repository::Module: one canonical spelling for every `.gitmodules`
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, DryRun: bool) -> Type<()>`: rewrite every `.gitmodules`
//!   under `Root` in canonical shape, adding a section for each index gitlink
//!   the file does not declare.
//! - `MUST` shape vendored repositories' `.gitmodules` like any other
//!   (mechanism: `Walk` has no vendored exclusion).
//! - `MUST` preserve comment lines (`#`/`;`) and re-emit every key (mechanism:
//!   `Parse` collects and `Render` writes all keys).
//! - `MUST` ensure every section carries `ignore = all` (mechanism: `Render`
//!   adds it when absent).
//! - `MUST` order keys `path`, `url`, `ignore`, `branch`, then remaining keys
//!   alphabetically (mechanism: `Order` and the sort).
//! - `MUST NOT` write a file when `DryRun` is true (mechanism: `if DryRun`
//!   before `fs::write`).
//! - Refuses malformed `.gitmodules` (unterminated section, line outside a
//!   section, line without `=`) as `Enum::Manifest` (mechanism: `Result` from
//!   `Parse`).
//! - Refuses a missing section URL by warning and leaving the section out
//!   (mechanism: `Option` from `URL`).
//!
//! ## Limits
//!
//! - Does not walk deeper than 6 levels; it skips `Target`, `node_modules`,
//!   `.git` and `vendor`.
//! - Does not add a section when the directory cannot be opened as a repository
//!   or its index cannot be read; those cases return no additions silently.
//! - Does not preserve blank-line layout; comments are re-emitted before the
//!   section they attach to.
//! - Does not validate that existing section names match the index; only
//!   missing index gitlinks are added.
//!
//! Implementation detail: `Document`, `Section`, `Outcome`, `Walk`, `Parse`,
//! `Render`, `Order`, `Reconcile`, `URL` and `Branch` are used by `Fn` alone.

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;

use Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Pool,
	Report,
};

/// One `.gitmodules` file: its comments and its sections.
struct Document {

	/// Comment lines before the first section.
	Prelude:Vec<String>,

	/// Sections in file order.
	Sections:Vec<Section>,
}

/// One `[submodule "..."]` section, its own comments and the keys it carries.
struct Section {

	/// The submodule name from the section header.
	Name:String,

	/// Comment lines attached to this section.
	Comments:Vec<String>,

	/// The `key = value` pairs in file order.
	Keys:Vec<(String, String)>,
}

/// Every directory under `Root` that holds a `.gitmodules`, bounded to depth
/// 6 and skipping `Target`, `node_modules`, `.git` and `vendor`.
///
/// The skip list keeps a build directory's copy of a dependency's own
/// `.gitmodules` out of the rewrite.
fn Walk(Root:&Path) -> Vec<PathBuf> {

	const Skipped:&[&str] = &["Target", "node_modules", ".git", "vendor"];

	const Depth:usize = 6;

	let mut Found = Vec::new();

	let mut Queue = VecDeque::from([(Root.to_path_buf(), 0usize)]);

	while let Some((Dir, Level)) = Queue.pop_front() {
		if Dir.join(".gitmodules").is_file() {
			Found.push(Dir.clone());
		}

		if Level >= Depth {
			continue;
		}

		let Entries = M!(Take_Ok_Or(fs::read_dir(&Dir), Entries, _, continue));

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if Skipped.iter().any(|Skip| Name == *Skip) {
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

	/// The `.gitmodules` path.
	File:PathBuf,

	/// Paths of sections added by `Reconcile`.
	Found:Vec<String>,

	/// Warnings produced by `Reconcile`.
	Warnings:Vec<String>,

	/// The canonical rendering.
	Rendered:String,

	/// The file's original content.
	Held:String,
}

/// Rewrite every `.gitmodules` we own in the canonical shape.
///
/// # Errors
///
/// Returns `Enum::IO` when a file cannot be read or written, or
/// `Enum::Manifest` when a file cannot be parsed.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {

	let Tree = Walk(Root);

	// Every file is its own read, parse, index reconcile and render, so the
	// pass runs on the pool; the reports and writes stay here, in tree order,
	// so a reader sees the same output as a sequential pass.
	let Outcomes = Pool::Fn(&Tree, |Target:&PathBuf| -> Type<Outcome> {
		let File = Target.join(".gitmodules");

		// Every `.gitmodules` in this tree is ours to shape: vendored
		// repositories declare the same sections and keys, so skipping them
		// would leave one tree in two formats.
		let Held = fs::read_to_string(&File).map_err(Enum::IO)?;

		let mut Document = Parse(&Held)?;

		let (Found, Warnings) = Reconcile(Target, &mut Document)?;

		let Rendered = Render(&Document);

		Ok(Outcome { File, Found, Held, Rendered, Warnings })
	})?;

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Added = 0usize;

	for Outcome in Outcomes {
		let File = Outcome.File;

		for Warning in &Outcome.Warnings {
			Report::Warn(&File.display().to_string(), Word::Submodule, Warning);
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

/// Add a section for every index gitlink the file does not declare, returning
/// the added paths and warnings.
fn Reconcile(
	At:&Path,

	Document:&mut Document,
) -> Type<(Vec<String>, Vec<String>)> {

	let Handle = M!(Take_Ok_Or(
		git2::Repository::open(At),

		Found,

		_,

		return Ok((Vec::new(), Vec::new()))
	));

	let Index = M!(Take_Ok_Or(
		Handle.index(),

		Found,

		_,

		return Ok((Vec::new(), Vec::new()))
	));

	let Declared:BBTreeSet<String> = Document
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

		let Url = M!(Let_Some(URL(&Handle, At, &Path), Url, {
			Warnings.push(format!(
				"{} has no recorded URL - section not added",

				Path
			));

			continue;
		}));

		let mut Keys:Vec<(String, String)> = vec![
			("path".to_string(), Path.clone()),

			("url".to_string(), Url),

			("ignore".to_string(), "all".to_string()),
		];

		match Branch(At, &Path) {
			Some(Branch) => {
				Keys.push(("branch".to_string(), Branch));
			},

			None => {},
		}

		Document.Sections.push(Section {
			Comments:Vec::new(),

			Keys,

			Name:Path.clone(),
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
///
/// # Errors
///
/// Returns `Enum::Manifest` for an unterminated section, a line outside a
/// section, or a line that is not a `key = value` pair.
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
					Comments:Vec::new(),

					Keys:Vec::new(),

					Name,
				});

				continue;
			},

			None => {},
		}

		let Current = M!(Let_Some(Out.Sections.last_mut(), Current, {
			return Err(Enum::Manifest(format!(
				"gitmodules: '{}' outside a section",

				Trimmed
			)));
		}));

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

	let mut Out = Hosted::Text::Builder::New();

	for Comment in &Document.Prelude {
		Out.Line(Comment);
	}

	if !Document.Prelude.is_empty() {
		Out.Line("");
	}

	for (Index, Each) in Document.Sections.iter().enumerate() {
		if Index > 0 {
			Out.Line("");
		}

		for Comment in &Each.Comments {
			Out.Line(Comment);
		}

		Out.Line(&format!("[submodule \"{}\"]", Each.Name));

		let mut Keys = Each.Keys.clone();

		// The tree convention is `ignore = all`; a section written by
		// `git submodule add` has no such line, so the renderer supplies it
		// rather than only re-emitting what the file happened to hold.
		if !Keys.iter().any(|(Key, _)| Key == "ignore") {
			Keys.push(("ignore".to_string(), "all".to_string()));
		}

		Keys.sort_by(|Left, Right| Order(&Left.0).cmp(&Order(&Right.0)));

		for (Key, Value) in Keys {
			Out.Line(&format!("	{} = {}", Key, Value));
		}
	}

	Out.Finish()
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
