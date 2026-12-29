//! # Build::Package::Digest: content digests of package copy inputs and outputs
//!
//! ## Contract
//!
//! - `Input(Source) -> Result<String, String>`: content digest of everything
//!   `Build::Package::Copy::Fn` materializes for one `Package_Source`: the
//!   executable bytes and node executable bytes of a Tauri package, every
//!   resource-map source tree bound to its map key and destination, and the
//!   whole Rest tree plus node executable bytes of a Rest package. Sources are
//!   read from the same owner paths `Copy` uses; no path string, timestamp or
//!   directory-enumeration order enters the digest.
//! - `Output(App_Root) -> Result<String, String>`: content digest of the
//!   complete materialized `app/` tree: every regular file and directory,
//!   including `out/`, `node_modules/`, `dist/`, `bin/` and `obj/`, sorted by
//!   forward-slashed relative path. A symbolic link or junction anywhere in the
//!   tree is refused because `Copy` materializes regular files only.
//! - `Outputs_Current(Outputs) -> Output_State`: shared stage-cache output
//!   checker for the recorded `app/` root rows: `Missing` when the root is
//!   absent or unreadable, `Changed` when it is a link, not a directory or its
//!   tree digest differs from the recorded digest, `Current` otherwise.
//! - `MUST` mirror the `Copy` traversal: symbolic links and junctions are
//!   followed while digesting copy inputs (as `Copy` dereferences them), a
//!   directory cycle is refused, entries are visited in sorted order, and every
//!   regular file is hashed through `Hosted::Digest::File`.
//! - `MUST NOT` reuse `Hosted::Digest::Tree::Directory` for package trees: its
//!   build/cache pruning (`Target`, `target`, `node_modules`, `.git`, `bin`,
//!   `obj`, `dist`, `out`) omits directories a portable package ships.
//!
//! ## Limits
//!
//! - Reads every input and output byte once per stage probe; that is the cost
//!   of content-based identity, not a parallel cache or memo.
//! - No timers, thresholds or process state: `Hosted::Digest` owns file
//!   hashing, `Hosted::Stage` owns digest canonicalization and telemetry, and
//!   `Hosted::Stage::Cache` owns the marker and key.

/// Content digest of everything one package copy materializes.
pub fn Input(Source:&Package_Source) -> Result<String, String> {
	let mut Parts:Vec<String> = vec![String::from("land.package-copy-input/1")];

	match Source.Source.as_str() {
		"Tauri" => {
			let Executable = Source.Executable.as_ref().ok_or_else(|| {
				String::from("Tauri package source has no executable record")
			})?;

			let Executable_Path = match &Source.Executable_Path {
				Some(Path) => PathBuf::from(Path),

				None => {
					PathBuf::from(&Source.Target_Dir).join(&Executable.Name)
				},
			};

			Parts.push(format!(
				"executable\t{}\t{}",
				Executable.Name,
				File_Digest(&Executable_Path, "executable")?
			));

			Parts.push(format!(
				"node\t{}\t{}",
				Source.Node.Name,
				File_Digest(Path::new(&Source.Node.Source), "node executable")?
			));

			let Root =
				std::fs::canonicalize(&Source.Land_Root).map_err(|Why| {
					format!(
						"canonicalize package Land root {}: {Why}",
						Source.Land_Root
					)
				})?;

			let Map = Source.Map.as_object().ok_or_else(|| {
				String::from("package resource map is not a JSON object")
			})?;

			let Base = Root.join("Element/Mountain");

			let mut Entries:Vec<(&String, &serde_json::Value)> =
				Map.iter().collect();

			Entries.sort_by(|Left, Right| Left.0.cmp(Right.0));

			for (Key, To) in Entries {
				let Destination = To.as_str().ok_or_else(|| {
					format!(
						"package resource destination for key `{Key}` is not a \
						 string"
					)
				})?;

				let From = Base.join(Key);

				let From_Full =
					std::fs::canonicalize(&From).map_err(|Why| {
						format!(
							"package resource source {} for key `{Key}`: {Why}",
							From.display()
						)
					})?;

				if !From_Full.starts_with(&Root) {
					return Err(format!(
						"package resource source {} for key `{Key}` is outside \
						 the Land root {}",
						From.display(),
						Root.display()
					));
				}

				Parts.push(format!(
					"resource\t{Key}\t{Destination}\t{}",
					Tree(&From_Full)?
				));
			}
		},

		"Rest" => {
			let Tree_Path = PathBuf::from(&Source.Target_Dir);

			if !Tree_Path.is_dir() {
				return Err(format!(
					"Rest package tree is missing: {}",
					Tree_Path.display()
				));
			}

			Parts.push(format!("rest\t{}", Tree(&Tree_Path)?));

			Parts.push(format!(
				"node\t{}\t{}",
				Source.Node.Name,
				File_Digest(Path::new(&Source.Node.Source), "node executable")?
			));
		},

		Other => {
			return Err(format!(
				"package source '{Other}' is not a known package source"
			));
		},
	}

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Ok(Hosted::Stage::Digest_Parts(&Refs))
}

/// Content digest of the complete materialized `app/` tree.
pub fn Output(App_Root:&Path) -> Result<String, String> {
	let Meta = std::fs::symlink_metadata(App_Root).map_err(|Why| {
		format!("package app root {}: {Why}", App_Root.display())
	})?;

	if super::Copy::Is_Link(&Meta) {
		return Err(format!(
			"package app root {} is a symbolic link or junction",
			App_Root.display()
		));
	}

	if !Meta.is_dir() {
		return Err(format!(
			"package app root {} is not a directory",
			App_Root.display()
		));
	}

	let mut Rows:Vec<(String, String)> = Vec::new();

	Walk_Output(App_Root, "", &mut Rows)?;

	Ok(Rows_Digest(&Rows))
}

/// Shared stage-cache output checker for the recorded `app/` root rows.
pub fn Outputs_Current(
	Outputs:&[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	let mut State = Output_State::Current;

	for Each in Outputs {
		let At = Path::new(&Each.At);

		let Meta = match std::fs::symlink_metadata(At) {
			Ok(Meta) => Meta,

			Err(_) => return Output_State::Missing,
		};

		if super::Copy::Is_Link(&Meta) || !Meta.is_dir() {
			State = Output_State::Changed;

			continue;
		}

		match Output(At) {
			Ok(Digest) if Digest == Each.Digest => {},

			_ => State = Output_State::Changed,
		}
	}

	State
}

/// Content digest of one source file or directory tree, following links as
/// `Copy` does and refusing a directory cycle.
fn Tree(From:&Path) -> Result<String, String> {
	let mut Rows:Vec<(String, String)> = Vec::new();

	let mut Active:BTreeSet<PathBuf> = BTreeSet::new();

	Walk_Input(From, "", &mut Active, &mut Rows)?;

	Ok(Rows_Digest(&Rows))
}

/// Walk one copy input, dereferencing symbolic links and junctions and
/// refusing a directory cycle.
fn Walk_Input(
	From:&Path,

	Relative:&str,

	Active:&mut BTreeSet<PathBuf>,

	Rows:&mut Vec<(String, String)>,
) -> Result<(), String> {
	let Meta = std::fs::metadata(From)
		.map_err(|Why| format!("package source {}: {Why}", From.display()))?;

	if Meta.is_dir() {
		let Canonical = std::fs::canonicalize(From).map_err(|Why| {
			format!("canonicalize package source {}: {Why}", From.display())
		})?;

		if !Active.insert(Canonical.clone()) {
			return Err(format!(
				"package source {} has a symbolic link or junction cycle at {}",
				From.display(),
				Canonical.display()
			));
		}

		Rows.push((
			match Relative.is_empty() {
				true => String::from("."),

				false => Relative.to_string(),
			},
			String::from("directory"),
		));

		let mut Entries:Vec<PathBuf> = Vec::new();

		for Entry in std::fs::read_dir(From).map_err(|Why| {
			format!("read directory {}: {Why}", From.display())
		})? {
			let Entry = Entry.map_err(|Why| {
				format!("read directory {}: {Why}", From.display())
			})?;

			Entries.push(Entry.path());
		}

		Entries.sort();

		for Entry in Entries {
			let Name = Entry.file_name().ok_or_else(|| {
				format!("package source {} has no file name", Entry.display())
			})?;

			let Child = match Relative.is_empty() {
				true => Name.to_string_lossy().into_owned(),

				false => format!("{Relative}/{}", Name.to_string_lossy()),
			};

			Walk_Input(&Entry, &Child, Active, Rows)?;
		}

		Active.remove(&Canonical);

		Ok(())
	} else if Meta.is_file() {
		let SHA = Hosted::Digest::File::Fn(From).map_err(|Why| {
			format!("digest package source {}: {Why}", From.display())
		})?;

		Rows.push((
			match Relative.is_empty() {
				true => String::from("."),

				false => Relative.to_string(),
			},
			SHA,
		));

		Ok(())
	} else {
		Err(format!(
			"package source {} is neither a file nor a directory",
			From.display()
		))
	}
}

/// Walk one materialized `app/` tree, refusing any link because `Copy` writes
/// regular files and directories only.
fn Walk_Output(
	At:&Path,

	Relative:&str,

	Rows:&mut Vec<(String, String)>,
) -> Result<(), String> {
	let Meta = std::fs::symlink_metadata(At)
		.map_err(|Why| format!("package app entry {}: {Why}", At.display()))?;

	if super::Copy::Is_Link(&Meta) {
		return Err(format!(
			"package app entry {} is a symbolic link or junction",
			At.display()
		));
	}

	if Meta.is_dir() {
		Rows.push((
			match Relative.is_empty() {
				true => String::from("."),

				false => Relative.to_string(),
			},
			String::from("directory"),
		));

		let mut Entries:Vec<PathBuf> = Vec::new();

		for Entry in std::fs::read_dir(At)
			.map_err(|Why| format!("read directory {}: {Why}", At.display()))?
		{
			let Entry = Entry.map_err(|Why| {
				format!("read directory {}: {Why}", At.display())
			})?;

			Entries.push(Entry.path());
		}

		Entries.sort();

		for Entry in Entries {
			let Name = Entry.file_name().ok_or_else(|| {
				format!(
					"package app entry {} has no file name",
					Entry.display()
				)
			})?;

			let Child = match Relative.is_empty() {
				true => Name.to_string_lossy().into_owned(),

				false => format!("{Relative}/{}", Name.to_string_lossy()),
			};

			Walk_Output(&Entry, &Child, Rows)?;
		}

		Ok(())
	} else if Meta.is_file() {
		let SHA = Hosted::Digest::File::Fn(At).map_err(|Why| {
			format!("digest package app file {}: {Why}", At.display())
		})?;

		Rows.push((
			match Relative.is_empty() {
				true => String::from("."),

				false => Relative.to_string(),
			},
			SHA,
		));

		Ok(())
	} else {
		Err(format!(
			"package app entry {} is neither a file nor a directory",
			At.display()
		))
	}
}

/// Canonical digest of sorted `<relative-path> TAB <file-sha256|directory>`
/// rows.
fn Rows_Digest(Rows:&[(String, String)]) -> String {
	let mut Sorted:Vec<&(String, String)> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Parts:Vec<String> = Sorted
		.iter()
		.map(|(Relative, SHA)| format!("{Relative}\t{SHA}"))
		.collect();

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Digest one required package input file, naming it like `Copy` does.
fn File_Digest(At:&Path, Label:&str) -> Result<String, String> {
	if !At.is_file() {
		return Err(format!("package {Label} is missing: {}", At.display()));
	}

	Hosted::Digest::File::Fn(At).map_err(|Why| {
		format!("digest package {Label} {}: {Why}", At.display())
	})
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use Hosted::Stage::Cache::Output_State;

use super::Schema::Package_Source;
