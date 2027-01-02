//! # Format::Integrity::Scan::Files: structural scan over every discovered source root.
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<(), String>`: discover every `Source` and
//!   `Configuration/Source` directory below `Element` and `Substrate`, walk
//!   every Rust and TypeScript/JavaScript file selected by the shared
//!   `Hosted::Scan::Policies::Extension_Policy::Integrity_Source` suffixes,
//!   parse it through `Integrity::Check`, and return the joined errors.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Scan`; the parent module owns the shared
//!   contract.

/// Parse every first-party Rust and TypeScript/JavaScript source below the
/// discovered source roots.
///
/// # Errors
///
/// Returns the joined structural errors for every file that fails its parser-
/// backed check.
pub fn Fn(Root: &std::path::Path) -> Result<(), String> {
	let Excluded = Hosted::Workspace::Exclude_List(Root);

	let mut Roots: Vec<std::path::PathBuf> = Vec::new();

	for Parent in ["Element", "Substrate"] {
		Discover(Root, &Root.join(Parent), &Excluded, &mut Roots);
	}

	Roots.sort();

	Roots.dedup();

	let Mutex = std::sync::Mutex::new(Vec::<String>::new());

	let Walk_Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: Extension_Policy::Integrity_Source.Suffixes(),

		Skip_Directories: Ignore_Directories,

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &Excluded,

		Root: Some(Root),

		Max_Bytes: None,

		Follow_Links: false,

		Refuse_Errors: false,
	};

	for Start in &Roots {
		for File in Hosted::Scan::Files::Fn(Start, &Walk_Options) {
			let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			let Label = Relative.as_str();

			let Ok(Text) = Hosted::Scan::File::Text(&File) else {
				continue;
			};

			let Result = match Language(&File) {
				Some(true) => {
					crate::Integrity::Check::Rust::Fn(Label, &Text)
				},

				Some(false) => {
					crate::Integrity::Check::TypeScript::Fn(Label, &Text)
				},

				None => Ok(()),
			};

			if let Err(Why) = Result {
				if let Ok(mut Errors) = Mutex.lock() {
					Errors.push(Why);
				}
			}
		}
	}

	let mut Errors = Mutex.into_inner().unwrap_or_default();

	Errors.sort();

	Errors.dedup();

	if Errors.is_empty() {
		return Ok(());
	}

	Err(format!(
		"{} source file(s) failed structural integrity: {}",
		Errors.len(),
		Errors.join("; ")
	))
}

/// Directory names never descended into while scanning.
const Ignore_Directories: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	".git",
	"dist",
	"Generated",
	"Documentation",
	"coverage",
	".turbo",
	".astro",
	"Dependency",
];

/// Whether a file is Rust (`Some(true)`) or TypeScript/JavaScript
/// (`Some(false)`), or neither. This language classifier stays local: it is the
/// parser choice, distinct from the scan's `Integrity_Source` extension policy.
fn Language(File: &std::path::Path) -> Option<bool> {
	let Extension = File
		.extension()
		.and_then(|Each| Each.to_str())
		.map(str::to_ascii_lowercase)?;

	match Extension.as_str() {
		"rs" => Some(true),

		"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
			Some(false)
		},

		_ => None,
	}
}

/// Collect source roots below one crate subtree, skipping non-source trees.
fn Discover(
	Root: &std::path::Path,

	At: &std::path::Path,

	Excluded: &[String],

	Out: &mut Vec<std::path::PathBuf>,
) {
	let Ok(Meta) = std::fs::symlink_metadata(At) else {
		return;
	};

	if !Meta.is_dir() {
		return;
	}

	let Relative = Hosted::Path::Relative_Or::Fn(Root, At);

	if Hosted::Workspace::Excludes(Excluded, &Relative) {
		return;
	}

	for Candidate in ["Configuration/Source", "Source"] {
		let Directory = At.join(Candidate);

		let Ok(Directory_Meta) = std::fs::symlink_metadata(&Directory) else {
			continue;
		};

		if Directory_Meta.is_dir()
			&& !Hosted::Workspace::Excludes(
				Excluded,
				&Hosted::Path::Relative_Or::Fn(Root, &Directory),
			)
		{
			Out.push(Directory);
		}
	}

	for Child in Hosted::Walk::Entries::Fn(At) {
		let Ok(Child_Meta) = std::fs::symlink_metadata(&Child) else {
			continue;
		};

		if !Child_Meta.is_dir() {
			continue;
		}

		let Some(Name) = Child.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		if Ignore_Directories.contains(&Name)
			|| matches!(
				Name,
				"Configuration"
					| "Source"
					| "Documentation"
					| "Test"
					| "tests"
					| "Tests"
			)
		{
			continue;
		}

		Discover(Root, &Child, Excluded, Out);
	}
}

use Hosted::Scan::Policies::Extension_Policy;
