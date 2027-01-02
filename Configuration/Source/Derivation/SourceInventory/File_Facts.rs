//! # Derivation::SourceInventory::File_Facts: canonical file path, byte and hash facts
//!
//! ## Contract
//!
//! - `Digest(Root, Relative) -> Result<(String, u64), String>`: the canonical
//!   lowercase SHA-256 and byte length of one repository-relative file through
//!   the same `Hosted::Scan::File::Digest` engine SourceInventory uses for
//!   `FileRow.Digest`/`FileRow.Bytes`; an unreadable path fails as
//!   `<Relative>: <why>`. `Text(Root, Relative)` reads UTF-8 source through the
//!   same shared scanner text reader.
//! - `Digest_Row(Root, Relative)` / `Missing_Row(Relative)`: canonical
//!   `Hosted::Certificate::DigestRow` builders (`File` row with the canonical
//!   digest/bytes and empty `Policy`; `Missing` row with empty digest/bytes), so
//!   generated certificates record the same entries and hashes as before.
//! - `Directory_Files(Root, Relative)`: sorted repository-relative files below
//!   one directory through `Hosted::Scan::Files::Try` (the one directory-file
//!   walker); `Fingerprint_Files(Root, Files, Directories)` builds the ordered
//!   flat input list: declared files first, then each directory's sorted files
//!   (an unreadable directory contributes no files).
//! - `Snapshot_Row<'a>(Snapshot, Path) -> Option<&'a FileRow::Struct>`: lookup of
//!   the derived SourceInventory file fact (path, crate, module path, language,
//!   origin, digest, bytes) when a snapshot is supplied.
//!
//! ## Limits
//!
//! - File facts only: no parsing, type rows or state. The SourceInventory
//!   snapshot scans `.rs`/`.ts` under `Element`, `Substrate` and `TelemetryStack`,
//!   so non-source inputs (`.config`, `Cargo.toml`, generated non-Rust/TS
//!   artifacts) use the same canonical file engine without a Snapshot FileRow;
//!   extending Snapshot facts to those inputs stays a separate change.

/// Canonical SHA-256 and byte length of one repository-relative file.
pub fn Digest(Root: &Path, Relative: &str) -> Result<(String, u64), String> {
	Hosted::Scan::File::Digest(&Root.join(Relative))
		.map_err(|Why| format!("{Relative}: {Why}"))
}

/// Canonical UTF-8 text read of one repository-relative file.
pub fn Text(Root: &Path, Relative: &str) -> Result<String, String> {
	Hosted::Scan::File::Text(&Join(Root, Relative))
		.map(|Each| Each.to_string())
		.map_err(|Why| format!("{Relative}: {Why}"))
}

/// Canonical `File` certificate digest row for one repository-relative file.
pub fn Digest_Row(Root: &Path, Relative: &str) -> Result<DigestRow, String> {
	let (SHA256, Bytes) = Digest(Root, Relative)?;

	Ok(DigestRow {
		Path: Relative.to_string(),

		Kind: String::from("File"),

		SHA256,

		Bytes,

		Policy: String::new(),
	})
}

/// Canonical `Missing` certificate digest row for one repository-relative path.
pub fn Missing_Row(Relative: &str) -> DigestRow {
	DigestRow {
		Path: Relative.to_string(),

		Kind: String::from("Missing"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

/// Sorted repository-relative files below one directory.
pub fn Directory_Files(Root: &Path, Relative: &str) -> Result<Vec<String>, String> {
	let Directory = Join(Root, Relative);

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: true,
	};

	let mut Files: Vec<PathBuf> = Hosted::Scan::Files::Try(&Directory, &Options)?;

	Files.sort();

	Ok(Files
		.into_iter()
		.map(|At| Hosted::Path::Relative_Or::Fn(Root, &At))
		.collect())
}

/// Ordered flat fingerprint input list: declared files, then each directory's
/// sorted files. An unreadable directory contributes no files.
pub fn Fingerprint_Files(
	Root: &Path,

	Files: &[&str],

	Directories: &[&str],
) -> Vec<String> {
	let mut Out: Vec<String> = Files.iter().map(|Each| (*Each).to_string()).collect();

	for Relative in Directories {
		if let Ok(Found) = Directory_Files(Root, Relative) {
			Out.extend(Found);
		}
	}

	Out
}

/// Derived SourceInventory file fact for one repository-relative path, when a
/// snapshot is supplied.
pub fn Snapshot_Row<'a>(
	Snapshot: &'a Snapshot::Struct,

	Path: &str,
) -> Option<&'a FileRow::Struct> {
	Snapshot.File(Path)
}

fn Join(Root: &Path, Relative: &str) -> PathBuf {
	let mut Out = Root.to_path_buf();

	for Part in Relative.split('/') {
		if !Part.is_empty() {
			Out.push(Part);
		}
	}

	Out
}

use std::path::{Path, PathBuf};

use Common::Ontology::Migration::Inventory::{FileRow, Snapshot};

use Hosted::Certificate::DigestRow;
