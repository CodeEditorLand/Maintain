//! # Build::Package::Checksum: deterministic SHA-256 sums for one package
//!
//! ## Contract
//!
//! - `Digest(Bytes) -> String`: uppercase SHA-256 hex through
//!   `Hosted::Digest::Bytes::Fn`, matching the `land.portable-package/v1`
//!   checksum spelling already consumed by `verify-package.mjs`.
//! - `Hash_File(Path) -> Result<String, String>`: uppercase SHA-256 of one
//!   file's raw bytes through `Hosted::Digest::File::Fn`.
//! - `Count(Root) -> Result<Counts, String>`: counts every regular file and
//!   directory below `Root` and sums every file's bytes. Nothing is pruned:
//!   `out/`, `node_modules/`, hidden files and Unicode names are all part of a
//!   portable package and of the checksum coverage.
//! - `Collect_Coverage(Package_Root) -> Result<Vec<String>, String>`: the
//!   canonical sorted relative paths covered by `SHA256SUMS.txt`: `BUILD.json`
//!   first, then every file under `app/`, forward-slashed and ordinal-sorted.
//! - `Collect_Rows(Package_Root) -> Result<Vec<Checksum_Row>, String>`: one
//!   hash row per covered path, hashing the actual bytes on disk.
//! - `Collect_Rows_Known(Package_Root, Known_App, Manifest_SHA256) ->
//!   Result<Vec<Checksum_Row>, String>`: the same rows, reusing the rendered
//!   `BUILD.json` digest and the known lowercase SHA-256 of unchanged `app/`
//!   files from the stage's tree digest pass instead of re-hashing them; any
//!   path without a known digest is hashed from disk as `Collect_Rows` does.
//! - `Render_Lines(Rows) -> String`: UTF-8 text with one `<SHA256>  <path>\n`
//!   line per row, LF line endings and a trailing newline. Callers write the
//!   bytes without a BOM.
//! - `Parse(Text) -> Parse_Result`: validates `<64 hex>  <relative path>`
//!   lines, reports malformed and duplicate entries, and reports whether paths
//!   are in canonical ordinal order. Backslash, drive, absolute and traversal
//!   paths are malformed; accepted paths are `BUILD.json` or `app/...`.
//!
//! ## Limits
//!
//! - Hashing is sequential per file and files are visited in sorted order; the
//!   row bytes are independent of directory enumeration order.
//! - Symbolic links are not followed as directories: a link entry is counted
//!   and hashed through its target file, matching a copied portable tree.

/// Uppercase SHA-256 hex of raw bytes.
pub fn Digest(Bytes:&[u8]) -> String {
	Hosted::Digest::Bytes::Fn(Bytes).to_ascii_uppercase()
}

/// Uppercase SHA-256 hex of one file's raw bytes.
pub fn Hash_File(Path:&Path) -> Result<String, String> {
	Hosted::Digest::File::Fn(Path).map(|Hex| Hex.to_ascii_uppercase())
}

/// One checksum row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checksum_Row {
	/// The forward-slashed path relative to the package root.
	pub Path:String,

	/// The uppercase SHA-256 hex of the file.
	pub SHA256:String,

	/// The file byte length.
	pub Bytes:u64,
}

/// One parsed checksum line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checksum_Entry {
	/// The forward-slashed relative path.
	pub Path:String,

	/// The uppercase SHA-256 hex from the line.
	pub SHA256:String,
}

/// The result of parsing one checksum file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parse_Result {
	/// Valid rows in file order.
	pub Rows:Vec<Checksum_Entry>,

	/// Malformed non-empty line samples, bounded to the first ten.
	pub Malformed:Vec<String>,

	/// Total malformed non-empty line count.
	pub Malformed_Count:u64,

	/// Duplicate path samples, bounded to the first ten.
	pub Duplicates:Vec<String>,

	/// Total duplicate path entry count.
	pub Duplicate_Count:u64,

	/// Whether valid rows are in strictly increasing ordinal path order.
	pub Sorted:bool,

	/// Non-empty line count, including malformed lines.
	pub Lines:u64,
}

/// Count every file, directory and byte below `Root`.
pub fn Count(Root:&Path) -> Result<Counts, String> {
	let mut Totals = Counts::default();

	Count_Visit(Root, &mut Totals)?;

	Ok(Totals)
}

fn Count_Visit(At:&Path, Totals:&mut Counts) -> Result<(), String> {
	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

		let Path = Entry.path();

		if std::fs::symlink_metadata(&Path)
			.map_err(|Why| format!("stat {}: {Why}", Path.display()))?
			.is_dir()
		{
			Totals.Directories += 1;

			Count_Visit(&Path, Totals)?;
		} else {
			Totals.Files += 1;

			Totals.Bytes += std::fs::metadata(&Path)
				.map_err(|Why| format!("stat {}: {Why}", Path.display()))?
				.len();
		}
	}

	Ok(())
}

/// The canonical sorted relative paths covered by `SHA256SUMS.txt`.
pub fn Collect_Coverage(Package_Root:&Path) -> Result<Vec<String>, String> {
	let Manifest_Path = Package_Root.join(Manifest_File);

	if !Manifest_Path.is_file() {
		return Err(format!("manifest absent: {}", Manifest_Path.display()));
	}

	let App_Root = Package_Root.join("app");

	if !App_Root.is_dir() {
		return Err(format!("app root absent: {}", App_Root.display()));
	}

	let mut Files:Vec<(String, PathBuf)> = Vec::new();

	Visit_Files(&App_Root, &App_Root, &mut Files)?;

	let mut Paths:Vec<String> = Vec::with_capacity(Files.len() + 1);

	Paths.push(Manifest_File.to_string());

	for (Relative, _) in Files {
		Paths.push(format!("app/{Relative}"));
	}

	Paths.sort_by(|Left, Right| Left.cmp(Right));

	Ok(Paths)
}

fn Visit_Files(
	Base:&Path,

	At:&Path,

	Out:&mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

	let mut Paths:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

		Paths.push(Entry.path());
	}

	Paths.sort();

	for Path in Paths {
		let Meta = std::fs::symlink_metadata(&Path)
			.map_err(|Why| format!("stat {}: {Why}", Path.display()))?;

		if Meta.is_dir() {
			Visit_Files(Base, &Path, Out)?;
		} else {
			let Relative = Path.strip_prefix(Base).map_err(|Why| {
				format!("relative path {}: {Why}", Path.display())
			})?;

			Out.push((
				{
					let Eliminated:Vec<String> = Relative
						.components()
						.map(|Each| {
							Each.as_os_str().to_string_lossy().into_owned()
						})
						.collect();

					Eliminated
				}
				.join("/"),
				Path,
			));
		}
	}

	Ok(())
}

/// Hash every covered path of one package.
pub fn Collect_Rows(Package_Root:&Path) -> Result<Vec<Checksum_Row>, String> {
	let Paths = Collect_Coverage(Package_Root)?;

	let mut Out:Vec<Checksum_Row> = Vec::with_capacity(Paths.len());

	for Relative in Paths {
		let Absolute = Package_Root.join(&Relative);

		let Meta = std::fs::metadata(&Absolute)
			.map_err(|Why| format!("stat {}: {Why}", Absolute.display()))?;

		Out.push(Checksum_Row {
			Path:Relative,
			SHA256:Hash_File(&Absolute)?,
			Bytes:Meta.len(),
		});
	}

	Ok(Out)
}

/// Hash every covered path of one package, reusing known app-file digests and
/// the rendered manifest digest for `BUILD.json`.
pub(super) fn Collect_Rows_Known(
	Package_Root:&Path,

	Known_App:&BBTreeMap<String, String>,

	Manifest_SHA256:&str,
) -> Result<Vec<Checksum_Row>, String> {
	let Paths = Collect_Coverage(Package_Root)?;

	let mut Out:Vec<Checksum_Row> = Vec::with_capacity(Paths.len());

	for Relative in Paths {
		let Absolute = Package_Root.join(&Relative);

		let Meta = std::fs::metadata(&Absolute)
			.map_err(|Why| format!("stat {}: {Why}", Absolute.display()))?;

		let SHA256 = if Relative == Manifest_File {
			Manifest_SHA256.to_string()
		} else {
			match Relative.strip_prefix("app/") {
				Some(App_Relative) => {
					match Known_App.get(App_Relative) {
						Some(SHA) => SHA.to_ascii_uppercase(),

						None => Hash_File(&Absolute)?,
					}
				},

				None => Hash_File(&Absolute)?,
			}
		};

		Out.push(Checksum_Row { Path:Relative, SHA256, Bytes:Meta.len() });
	}

	Ok(Out)
}

/// Render the canonical checksum file text.
pub fn Render_Lines(Rows:&[Checksum_Row]) -> String {
	let mut Text = String::new();

	for Row in Rows {
		Text.push_str(&Row.SHA256);

		Text.push_str("  ");

		Text.push_str(&Row.Path);

		Text.push('\n');
	}

	Text
}

/// Parse one checksum file text.
pub fn Parse(Text:&str) -> Parse_Result {
	let mut Out = Parse_Result { Sorted:true, ..Parse_Result::default() };

	let mut Raw_Lines:Vec<&str> = Text.split('\n').collect();

	if Raw_Lines.last() == Some(&"") {
		Raw_Lines.pop();
	}

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Previous:Option<String> = None;

	for Raw in Raw_Lines {
		let Line = Raw.strip_suffix('\r').unwrap_or(Raw);

		if Line.is_empty() {
			Out.Lines += 1;

			Out.Malformed_Count += 1;

			if Out.Malformed.len() < 10 {
				Out.Malformed.push(String::from("<empty line>"));
			}

			continue;
		}

		Out.Lines += 1;

		let Some((SHA256, Path)) = Parse_Line(Line) else {
			Out.Malformed_Count += 1;

			if Out.Malformed.len() < 10 {
				Out.Malformed.push(Line.chars().take(120).collect());
			}

			continue;
		};

		if !Seen.insert(Path.clone()) {
			Out.Duplicate_Count += 1;

			if Out.Duplicates.len() < 10 {
				Out.Duplicates.push(Path.clone());
			}

			continue;
		}

		if let Some(Last) = &Previous {
			if Path.as_str() <= Last.as_str() {
				Out.Sorted = false;
			}
		}

		Previous = Some(Path.clone());

		Out.Rows.push(Checksum_Entry { Path, SHA256 });
	}

	Out
}

fn Parse_Line(Line:&str) -> Option<(String, String)> {
	if Line.as_bytes().len() < 64 + 2 + 1 {
		return None;
	}

	if !Line.is_char_boundary(64) || !Line.is_char_boundary(66) {
		return None;
	}

	let Hex = &Line[..64];

	if !Hex.bytes().all(|Byte| Byte.is_ascii_hexdigit()) {
		return None;
	}

	if &Line[64..66] != "  " {
		return None;
	}

	let Path = &Line[66..];

	if !Safe_Relative(Path) {
		return None;
	}

	Some((Hex.to_ascii_uppercase(), Path.to_string()))
}

fn Safe_Relative(Path:&str) -> bool {
	if Path.is_empty() || Path.contains('\\') || Path.contains(':') {
		return false;
	}

	if Path.starts_with('/') {
		return false;
	}

	if {
		let Eliminated:Vec<&str> = Path.split('/').collect();

		Eliminated
	}
	.iter()
	.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")
	{
		return false;
	}

	Path == Manifest_File || Path.starts_with("app/")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Schema::{Counts, Manifest_File};
