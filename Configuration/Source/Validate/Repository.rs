//! # Validate::Repository: read-only repository helpers for static validators
//!
//! ## Contract
//!
//! - `Read_Text`: reads a file as UTF-8 with lossy replacement (the JavaScript
//!   validators' `readFileSync(..., "utf8")` behaviour) and strips a leading
//!   byte-order mark.
//! - `Read_JSON`: strict `serde_json` parse returning `Err(message)` instead of
//!   panicking, so one malformed manifest cannot hide the rest.
//! - `SHA256_File`: lowercase SHA-256 hex through `Hosted::Digest::File::Fn`.
//! - `Walk`: recursive, name-sorted file listing with extension suffixes,
//!   ignored directory names, workspace-excluded paths skipped (derived from
//!   the nearest Cargo workspace root's `[workspace] exclude` list), an
//!   optional file-name predicate and an optional byte cap; absent directories
//!   yield no files.
//! - `List_Directory`: name-sorted `(name, is_dir, is_file)` entries.
//! - `Diff_Sets`, `Sample`, `Line_At`, `Human_Bytes`, `To_Posix`,
//!   `Relative_To`, `Resolve`: pure helpers with the same observable results as
//!   the JavaScript `lib/Repository.mjs` functions.
//! - `Write_JSON`: deterministic tab-indented JSON with a trailing newline;
//!   only the ratchet baselines are ever written, and
//!   only under the explicit `--UpdateBaseline` flag.
//! - `MUST NOT` write any other file (mechanism: every other helper is a read
//!   or a pure function).
//!
//! ## Limits
//!
//! - `Walk` ignores unreadable entries silently, like the JavaScript walker.
//! - Directory-name ignores match a single path component; a value containing a
//!   slash (such as `assets/maps`) never matches, preserving the JavaScript
//!   behaviour of the bundle validator's ignore list.
//! - `Line_At` takes a UTF-8 byte offset; newline positions agree with the
//!   JavaScript UTF-16 offset for every line start.
//! - Workspace exclusion is path-based only; a walk whose start is itself
//!   excluded yields no files, and a missing workspace manifest excludes
//!   nothing.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

/// Convert a native path to forward slashes.
pub fn To_Posix(Value:&Path) -> String {
	Value.to_string_lossy().replace('\\', "/")
}

/// Path relative to `Root` in forward-slash form; an unrelated path is
/// returned in full.
pub fn Relative_To(Root:&Path, Path:&Path) -> String {
	match Path.strip_prefix(Root) {
		Ok(Relative) => To_Posix(Relative),

		Err(_) => To_Posix(Path),
	}
}

/// Whether the path exists.
pub fn Exists(Path:&Path) -> bool { Path.exists() }

/// Whether the path is a regular file.
pub fn Is_File(Path:&Path) -> bool { Path.is_file() }

/// Whether the path is a directory.
pub fn Is_Directory(Path:&Path) -> bool { Path.is_dir() }

/// Read UTF-8 text with lossy replacement and a stripped leading BOM.
pub fn Read_Text(Path:&Path) -> Result<String, String> {
	let Bytes = std::fs::read(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Text = String::from_utf8_lossy(&Bytes).into_owned();

	let Text = match Text.strip_prefix('\u{FEFF}') {
		Some(Stripped) => Stripped.to_string(),

		None => Text,
	};

	Ok(Text)
}

/// Parse strict JSON from a file; `Err(message)` when unreadable or invalid.
pub fn Read_JSON(Path:&Path) -> Result<serde_json::Value, String> {
	serde_json::from_str::<serde_json::Value>(&Read_Text(Path)?)
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}

/// Lowercase SHA-256 hex digest of a file's bytes.
pub fn SHA256_File(Path:&Path) -> Result<String, String> {
	Hosted::Digest::File::Fn(Path)
}

/// Sorted directory entries as `(name, is_dir, is_file)`; an absent or
/// unreadable directory yields an empty list.
pub fn List_Directory(Directory:&Path) -> Vec<(String, bool, bool)> {
	let Reader = match std::fs::read_dir(Directory) {
		Ok(Reader) => Reader,

		Err(_) => return Vec::new(),
	};

	let mut Out:Vec<(String, bool, bool)> = Vec::new();

	for Entry in Reader.flatten() {
		let Name = Entry.file_name().to_string_lossy().into_owned();

		let (Is_Dir, Is_File) = match Entry.file_type() {
			Ok(File_Type) => (File_Type.is_dir(), File_Type.is_file()),

			Err(_) => (false, false),
		};

		Out.push((Name, Is_Dir, Is_File));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

/// Options for `Walk`.
pub struct Walk_Options<'a> {
	/// Keep files whose name ends with any of these suffixes (e.g. `.rs`).
	pub Extensions:Option<&'a [&'a str]>,

	/// Directory names never descended into.
	pub Ignore_Dirs:&'a [&'a str],

	/// Optional predicate on the file name.
	pub Ignore_File:Option<&'a dyn Fn(&str) -> bool>,

	/// Optional maximum file size in bytes.
	pub Max_Bytes:Option<u64>,
}

impl<'a> Walk_Options<'a> {
	/// The defaults: every file, the usual build/cache directories ignored.
	pub fn Default() -> Self {
		Self {
			Extensions:None,

			Ignore_Dirs:Default_Ignore_Dirs(),

			Ignore_File:None,

			Max_Bytes:None,
		}
	}
}

/// Directory names never descended into unless a caller overrides them.
pub fn Default_Ignore_Dirs() -> &'static [&'static str] {
	&["Target", "node_modules", ".git", ".turbo", ".astro", "dist", "coverage"]
}

fn Visit(
	Directory:&Path,

	Relative_Directory:&str,

	Options:&Walk_Options<'_>,

 	Workspace_Prefix:&str,

 	Excluded:&[String],

	Found:&mut Vec<PathBuf>,
) {
	let Reader = match std::fs::read_dir(Directory) {
		Ok(Reader) => Reader,

		Err(_) => return,
	};

	let mut Entries:Vec<(String, PathBuf, bool, bool)> = Vec::new();

	for Entry in Reader.flatten() {
		let Name = Entry.file_name().to_string_lossy().into_owned();

		let Path = Entry.path();

		let (Is_Dir, Is_File) = match Entry.file_type() {
			Ok(File_Type) => (File_Type.is_dir(), File_Type.is_file()),

			Err(_) => continue,
		};

		Entries.push((Name, Path, Is_Dir, Is_File));
	}

	Entries.sort_by(|A, B| A.0.cmp(&B.0));

	for (Name, Path, Is_Dir, Is_File) in Entries {
		let Relative_Path = match Relative_Directory.is_empty() {
			true => Name.clone(),

			false => format!("{Relative_Directory}/{Name}"),
		};

		if Is_Dir {
			if Options.Ignore_Dirs.iter().any(|Each| *Each == Name) {
				continue;
			}

 			let Workspace_Relative = match Workspace_Prefix.is_empty() {
 				true => Relative_Path.clone(),

 				false => format!("{Workspace_Prefix}/{Relative_Path}"),
 			};

 			if crate::Build::Resolution::WorkspaceTopology::Member::Excludes(
 				Excluded,
 				&Workspace_Relative,
 			) {
 				continue;
 			}

 			Visit(
 				&Path,
 				&Relative_Path,
 				Options,
 				Workspace_Prefix,
 				Excluded,
 				Found,
 			);

			continue;
		}

		if !Is_File {
			continue;
		}

		if let Some(Extensions) = Options.Extensions {
			if !Extensions.iter().any(|Extension| Name.ends_with(Extension)) {
				continue;
			}
		}

		if let Some(Ignore) = Options.Ignore_File {
			if Ignore(&Name) {
				continue;
			}
		}

		if let Some(Max) = Options.Max_Bytes {
			match std::fs::metadata(&Path) {
				Ok(Metadata) if Metadata.len() <= Max => {},

				_ => continue,
			}
		}

		Found.push(Path);
	}
}

/// Recursively list files under `Start` in name-sorted depth-first order.
pub fn Walk(Start:&Path, Options:&Walk_Options<'_>) -> Vec<PathBuf> {
	let mut Found:Vec<PathBuf> = Vec::new();

	if Is_Directory(Start) {
 		let (Workspace_Prefix, Excluded) =
 			match Hosted::File::Workspace_Root::Fn(Start) {
 				Some(Root) => (
 					Relative_To(&Root, Start),
 					crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(
 						&Root,
 					),
 				),

 				None => (String::new(), Vec::new()),
 			};

 		if !crate::Build::Resolution::WorkspaceTopology::Member::Excludes(
 			&Excluded,
 			&Workspace_Prefix,
 		) {
 			Visit(
 				Start,
 				"",
 				Options,
 				&Workspace_Prefix,
 				&Excluded,
 				&mut Found,
 			);
 		}
	}

	Found
}

/// 1-based line number of a byte offset in `Text`.
pub fn Line_At(Text:&str, Offset:usize) -> usize {
	let End = Offset.min(Text.len());

	let mut Line = 1usize;

	for Byte in Text.as_bytes().iter().take(End) {
		if *Byte == b'\n' {
			Line += 1;
		}
	}

	Line
}

/// Write deterministic, tab-indented JSON with a trailing newline.
pub fn Write_JSON(Path:&Path, Value:&serde_json::Value) -> Result<(), String> {
	let mut Buffer:Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Buffer,
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	Value
		.serialize(&mut Serializer)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Buffer.push(b'\n');

	Hosted::File::WriteChangedBytes::Fn(Path, &Buffer)
		.map(|_| ())
		.map_err(|Error| format!("{}: {Error}", Path.display()))
}

/// Sorted missing and extra members between two string collections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diff {
	/// Expected but absent.
	pub Missing:Vec<String>,

	/// Present but not expected.
	pub Extra:Vec<String>,
}

/// Compare two string collections; returns sorted missing and extra lists.
pub fn Diff_Sets(Expected:&[String], Actual:&[String]) -> Diff {
	let Expected_Set:BTreeSet<String> = Expected.iter().cloned().collect();

	let Actual_Set:BTreeSet<String> = Actual.iter().cloned().collect();

	Diff {
		Missing:Expected_Set.difference(&Actual_Set).cloned().collect(),

		Extra:Actual_Set.difference(&Expected_Set).cloned().collect(),
	}
}

/// Render a bounded sample list for report details.
pub fn Sample(Items:&[String], Limit:usize) -> String {
	let Shown =
		Items.iter().take(Limit).cloned().collect::<Vec<String>>().join("; ");

	match Items.len() > Limit {
		true => format!("{Shown}; … (+{} more)", Items.len() - Limit),

		false => Shown,
	}
}

/// Format a byte count the way the JavaScript validators do.
pub fn Human_Bytes(Bytes:u64) -> String {
	if Bytes < 1024 {
		return format!("{Bytes} B");
	}

	if Bytes < 1024 * 1024 {
		return format!("{:.1} KiB", Bytes as f64 / 1024.0);
	}

	format!("{:.2} MiB", Bytes as f64 / (1024.0 * 1024.0))
}

/// Resolve `Path` against `Root` unless it is already absolute.
pub fn Resolve(Root:&Path, Path:&str) -> PathBuf {
	let Candidate = Path::new(Path);

	match Candidate.is_absolute() {
		true => Candidate.to_path_buf(),

		false => Root.join(Candidate),
	}
}

use serde::Serialize as _;
