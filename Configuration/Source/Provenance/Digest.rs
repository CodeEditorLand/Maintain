//! # Provenance::Digest: deterministic SHA-256 of files, trees, globs and declared rows
//!
//! ## Contract
//!
//! - `File(Path) -> (SHA256, Bytes)`: SHA-256 of the raw file bytes.
//! - `Directory(Dir) -> (SHA256, Bytes)`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every file below `Dir`;
//!   `Bytes` is the total file-byte count.
//! - `Glob(Root, Pattern) -> (SHA256, Bytes)`: the same canonical rows over
//!   every file matching `Pattern`, relative to `Root`; empty when nothing
//!   matches.
//! - `Input(Root, Declared)` / `Output(Root, Declared)`: classify and digest
//!   one ledger input/output. Inputs are `File`, `Directory`, `Glob`, `Missing`
//!   or `Symbolic`; outputs are `File`, `Directory`, `Section`, `Missing` and
//!   carry their `CheckedIn`/`BuildOnly` policy.
//! - `MUST NOT` invent a digest for a symbolic input.
//!
//! ## Limits
//!
//! - Walks regular files only: symbolic links are skipped, build/cache
//!   directories (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`,
//!   `dist`, `out`) are pruned, and the rest are sorted by forward-slashed
//!   relative path.

use std::path::{Path, PathBuf};

const SKIP_DIRECTORIES:&[&str] =
	&["Target", "target", "node_modules", ".git", "bin", "obj", "dist", "out"];

/// SHA-256 and byte length of one file.
///
/// Routed through the shared opt-in metadata-validated digest memo
/// (`Hosted::Derivation::Incremental::File_Digest_IO`): the returned digest
/// is always the SHA-256 of the raw bytes; unchanged files (same size, mtime,
/// ctime/change time and file id) are not re-read when `LAND_DERIVER_CACHE`
/// is `auto`. The error spelling is unchanged (`<path>: <error>`).
pub fn File(Path:&Path) -> Result<(String, u64), String> {
	Hosted::Derivation::Incremental::File_Digest_IO(Path)
		.map_err(|Why| format!("{}: {Why}", Path.display()))
}

fn Visit(
	Base:&Path,
	At:&Path,
	Out:&mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let mut Paths:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Why| format!("{}: {Why}", At.display()))?;

		Paths.push(Entry.path());
	}

	Paths.sort();

	for Path in Paths {
		let Meta = std::fs::symlink_metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if Meta.file_type().is_symlink() {
			continue;
		}

		if Meta.is_dir() {
			let Name = Path
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			if SKIP_DIRECTORIES.iter().any(|Each| *Each == Name) {
				continue;
			}

			Visit(Base, &Path, Out)?;
		} else if Meta.is_file() {
			let Relative = Path
				.strip_prefix(Base)
				.map_err(|Why| format!("{}: {Why}", Path.display()))?;

			let Parts:Vec<String> = Relative
				.components()
				.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
				.collect();

			Out.push((Parts.join("/"), Path));
		}
	}

	Ok(())
}

fn Files_Of(Base:&Path) -> Result<Vec<(String, PathBuf)>, String> {
	let mut Out:Vec<(String, PathBuf)> = Vec::new();

	Visit(Base, Base, &mut Out)?;

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

fn Rows(Files:&[(String, PathBuf)]) -> Result<(String, u64), String> {
	// Hash files with the bounded worker pool, then aggregate the canonical
	// rows strictly in sorted `Files` order: the digest bytes are identical to
	// the sequential loop regardless of scheduling or worker count.
	let Workers = Hosted::Derivation::Incremental::Workers();

	let Digests = match Hosted::Derivation::Incremental::Parallel_Try_Map(
		Files,
		Workers,
		|_, Each| File(&Each.1),
		None,
	) {
		Hosted::Derivation::Incremental::Map_Outcome::Completed(Values) => {
			Values
		},

		Hosted::Derivation::Incremental::Map_Outcome::Failed(Why) => {
			return Err(Why);
		},

		Hosted::Derivation::Incremental::Map_Outcome::Cancelled => {
			return Err(String::from("file digest cancelled"));
		},
	};

	let mut Buffer:Vec<u8> = Vec::new();

	let mut Total:u64 = 0;

	for ((Relative, _), (SHA, Bytes)) in Files.iter().zip(Digests) {
		Buffer.extend_from_slice(Relative.as_bytes());

		Buffer.push(0);

		Buffer.extend_from_slice(SHA.as_bytes());

		Buffer.push(b'\n');

		Total += Bytes;
	}

	Ok((Hosted::Digest::Bytes::Fn(&Buffer), Total))
}

/// Digest one directory tree.
pub fn Directory(Dir:&Path) -> Result<(String, u64), String> {
	let Files = Files_Of(Dir)?;

	Rows(&Files)
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root:&Path, Pattern:&str) -> Result<(String, u64), String> {
	let Glob = globset::Glob::new(Pattern)
		.map_err(|Why| format!("glob `{Pattern}`: {Why}"))?;

	let Matcher = Glob.compile_matcher();

	let Prefix = Pattern.split(['*', '?', '[']).next().unwrap_or("");

	let Base_Relative = match Prefix.rfind('/') {
		Some(At) => &Prefix[..At],

		None => "",
	};

	let Base = match Base_Relative.is_empty() {
		true => Root.to_path_buf(),

		false => Root.join(Base_Relative),
	};

	if !Base.is_dir() {
		return Ok((String::new(), 0));
	}

	let mut Matched:Vec<(String, PathBuf)> = Vec::new();

	for (Relative, Path) in Files_Of(&Base)? {
		let Full = match Base_Relative.is_empty() {
			true => Relative,

			false => format!("{Base_Relative}/{Relative}"),
		};

		if Matcher.is_match(Full.as_str()) {
			Matched.push((Full, Path));
		}
	}

	Matched.sort_by(|A, B| A.0.cmp(&B.0));

	Rows(&Matched)
}

fn Symbolic(Path:&str) -> super::Model::Digest_Row::Struct {
	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),
		Kind:String::from("Symbolic"),
		SHA256:String::new(),
		Bytes:0,
		Policy:String::new(),
	}
}

fn Missing(Path:&str) -> super::Model::Digest_Row::Struct {
	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),
		Kind:String::from("Missing"),
		SHA256:String::new(),
		Bytes:0,
		Policy:String::new(),
	}
}

fn Pathish(Text:&str) -> bool { Text.contains('/') || Text.contains('.') }

fn Clean(Declared:&str) -> &str {
	let Trimmed = Declared.trim();

	match Trimmed.find(" (") {
		Some(At) => Trimmed[..At].trim(),

		None => Trimmed,
	}
}

/// Classify and digest one declared input.
pub fn Input(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {
	let Path = Clean(Declared);

	let Has_Glob = Path.contains('*') || Path.contains('?');

	if Path.is_empty()
		|| (!Pathish(Path) && !Has_Glob)
		|| (Path.contains(' ') && !Path.contains('/'))
	{
		return Symbolic(Path);
	}

	let Full = Root.join(Path);

	if Full.is_file() {
		if let Ok((SHA, Bytes)) = File(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),
				Kind:String::from("File"),
				SHA256:SHA,
				Bytes,
				Policy:String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Ok((SHA, Bytes)) = Directory(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),
				Kind:String::from("Directory"),
				SHA256:SHA,
				Bytes,
				Policy:String::new(),
			};
		}
	}

	if Has_Glob {
		if let Ok((SHA, Bytes)) = Glob(Root, Path) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),
				Kind:String::from("Glob"),
				SHA256:SHA,
				Bytes,
				Policy:String::new(),
			};
		}
	}

	match Pathish(Path) {
		true => Missing(Path),

		false => Symbolic(Path),
	}
}

/// Classify and digest one declared output.
pub fn Output(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {
	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match super::Contract::Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) = if Full.is_file() {
		match File(&Full) {
			Ok((SHA, Bytes)) => {
				let Kind = match Section {
					true => "Section",

					false => "File",
				};

				(Kind, SHA, Bytes)
			},

			Err(_) => ("Missing", String::new(), 0),
		}
	} else if Full.is_dir() {
		match Directory(&Full) {
			Ok((SHA, Bytes)) => ("Directory", SHA, Bytes),

			Err(_) => ("Missing", String::new(), 0),
		}
	} else {
		("Missing", String::new(), 0)
	};

	super::Model::Digest_Row::Struct {
		Path:Declared.to_string(),
		Kind:Kind.to_string(),
		SHA256:SHA,
		Bytes,
		Policy:Policy.to_string(),
	}
}
