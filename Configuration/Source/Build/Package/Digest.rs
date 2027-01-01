//! # Build::Package::Digest: content digests and copy plans for package staging
//!
//! ## Contract
//!
//! - `Plan(Source) -> Result<Copy_Plan, String>`: the one content-addressed
//!   copy plan shared by the input digest and `Build::Package::Copy`: every
//!   directory and regular file `Copy` materializes under `app/`, each file
//!   bound to its destination-relative path, source path and SHA-256, plus the
//!   input digest over the executable/node labels, resource map keys and
//!   destinations and every source tree digest. Sources are read from the same
//!   owner paths `Copy` uses; no path string, timestamp or
//!   directory-enumeration order enters the digest.
//! - `Input(Source) -> Result<String, String>`: the input digest of `Plan`.
//! - `Output(App_Root) -> Result<String, String>`: content digest of the
//!   complete materialized `app/` tree: every regular file and directory,
//!   including `out/`, `node_modules/`, `dist/`, `bin/` and `obj/`, sorted by
//!   forward-slashed relative path. A symbolic link or junction anywhere in the
//!   tree is refused because `Copy` materializes regular files only.
//! - `Output_Rows(App_Root) -> Result<(Vec<(String, String)>, String),
//!   String>`: the sorted rows and digest of the same tree, reused by `Emit`
//!   for checksum rows and by `Copy` for per-file reuse decisions.
//! - `Plan_Output_Rows(Plan) -> (Vec<(String, String)>, String)`: the rows and
//!   digest of the `app/` tree the copy plan materializes (root plus planned
//!   directories and files with their plan digests), so a successful copy
//!   records its marker and checksum rows without re-hashing the new tree.
//! - `Outputs_Current(Outputs) -> Output_State`: shared stage-cache output
//!   checker for the recorded `app/` root rows: `Missing` when the root is
//!   absent or unreadable, `Changed` when it is a link, not a directory or its
//!   tree digest differs from the recorded digest, `Current` otherwise.
//! - `Outputs_Current_Capture(Outputs, Capture)`: the same checker that also
//!   captures the current sorted `app/` tree rows so the stage can reuse
//!   unchanged files without hashing the tree twice.
//! - `MUST` mirror the `Copy` traversal: symbolic links and junctions are
//!   followed while digesting copy inputs (as `Copy` dereferences them), a
//!   directory cycle is refused, entries are visited in sorted order, and every
//!   regular file is hashed through `Hosted::Digest::File`. File hashing runs
//!   over the existing ordered Maintain pool (`Runtime::Pool::Ordered::Each`,
//!   bounded by `Hosted::Execution::Topology::Maintain().Rayon.Workers`:
//!   `MAINTAIN_WORKERS` or memory-aware adaptive sizing) and results are
//!   reassembled in input order.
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

/// One source file to materialize under `app/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Copy_File {
	/// Forward-slashed destination path relative to `app/`.
	pub(super) Relative: String,

	/// Source file path copied when the destination is absent or differs.
	pub(super) Source: PathBuf,

	/// Lowercase SHA-256 of the source file bytes.
	pub(super) Digest: String,
}

/// Content-addressed copy plan shared by the input digest and incremental copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Copy_Plan {
	/// Digest of every copy input and its configuration label.
	pub(super) Input_Digest: String,

	/// Forward-slashed directories to create under `app/`, sorted and unique.
	pub(super) Directories: Vec<String>,

	/// Files to materialize under `app/`, sorted by destination path.
	pub(super) Files: Vec<Copy_File>,
}

/// Content digest of everything one package copy materializes.
pub fn Input(Source: &Package_Source) -> Result<String, String> {
	Plan(Source).map(|Each| Each.Input_Digest)
}

/// Content-addressed plan of everything one package copy materializes.
pub(super) fn Plan(Source: &Package_Source) -> Result<Copy_Plan, String> {
	let mut Parts: Vec<String> =
		vec![String::from("land.package-copy-input/1")];

	let mut Directories: Vec<String> = Vec::new();

	let mut Files: Vec<Copy_File> = Vec::new();

	match Source.Source.as_str() {
		"Tauri" => {
			let Executable = Source.Executable.as_ref().ok_or_else(|| {
				String::from("Tauri package source has no executable record")
			})?;

			super::Copy::Safe_Name(&Executable.Name, "executable")?;

			let Executable_Path = match &Source.Executable_Path {
				Some(Path) => PathBuf::from(Path),

				None => {
					PathBuf::from(&Source.Target_Dir).join(&Executable.Name)
				},
			};

			let Executable_Digest =
				File_Digest(&Executable_Path, "executable")?;

			Parts.push(format!(
				"executable\t{}\t{}",
				Executable.Name, Executable_Digest
			));

			Files.push(Copy_File {
				Relative: Executable.Name.clone(),

				Source: Executable_Path,

				Digest: Executable_Digest,
			});

			super::Copy::Safe_Name(&Source.Node.Name, "node executable")?;

			let Node_Path = PathBuf::from(&Source.Node.Source);

			let Node_Digest = File_Digest(&Node_Path, "node executable")?;

			Parts.push(format!("node\t{}\t{}", Source.Node.Name, Node_Digest));

			Files.push(Copy_File {
				Relative: Source.Node.Name.clone(),

				Source: Node_Path,

				Digest: Node_Digest,
			});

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

			let mut Entries: Vec<(&String, &serde_json::Value)> =
				Map.iter().collect();

			Entries.sort_by(|Left, Right| Left.0.cmp(Right.0));

			for (Key, To) in Entries {
				let Destination = To.as_str().ok_or_else(|| {
					format!(
						"package resource destination for key `{Key}` is not a \
						 string"
					)
				})?;

				super::Copy::Safe_Relative(Destination)?;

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

				let Rows = Tree_Rows(&From_Full)?;

				Parts.push(format!(
					"resource\t{Key}\t{Destination}\t{}",
					Rows_Digest(&Rows)
				));

				Append_Tree(
					&From_Full,
					Destination,
					&Rows,
					&mut Directories,
					&mut Files,
				);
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

			let Rows = Tree_Rows(&Tree_Path)?;

			Parts.push(format!("rest\t{}", Rows_Digest(&Rows)));

			Append_Tree(&Tree_Path, "", &Rows, &mut Directories, &mut Files);

			super::Copy::Safe_Name(&Source.Node.Name, "node executable")?;

			let Node_Path = PathBuf::from(&Source.Node.Source);

			let Node_Digest = File_Digest(&Node_Path, "node executable")?;

			Parts.push(format!("node\t{}\t{}", Source.Node.Name, Node_Digest));

			Files.push(Copy_File {
				Relative: Source.Node.Name.clone(),

				Source: Node_Path,

				Digest: Node_Digest,
			});
		},

		Other => {
			return Err(format!(
				"package source '{Other}' is not a known package source"
			));
		},
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Input_Digest = Hosted::Stage::Digest_Parts(&Refs);

	Files.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

	Include_Ancestors(&mut Directories, &Files);

	Directories.sort();

	Directories.dedup();

	Ok(Copy_Plan { Input_Digest, Directories, Files })
}

/// Bind one walked source tree to its destination under `app/`.
fn Append_Tree(
	From_Full: &Path,

	Destination: &str,

	Rows: &[(String, String)],

	Directories: &mut Vec<String>,

	Files: &mut Vec<Copy_File>,
) {
	for (Relative, SHA) in Rows {
		let Target = Destination_Path(Destination, Relative);

		if SHA.as_str() == "directory" {
			if !Target.is_empty() {
				Directories.push(Target);
			}

			continue;
		}

		let Source = match Relative.as_str() {
			"." => From_Full.to_path_buf(),

			_ => From_Full.join(Relative),
		};

		Files.push(Copy_File { Relative: Target, Source, Digest: SHA.clone() });
	}
}

/// Join one walked relative path under a mapped destination.
fn Destination_Path(Destination: &str, Relative: &str) -> String {
	let Relative = match Relative {
		"." => "",

		Other => Other,
	};

	match (Destination.is_empty(), Relative.is_empty()) {
		(true, true) => String::new(),

		(true, false) => Relative.to_string(),

		(false, true) => Destination.to_string(),

		(false, false) => format!("{Destination}/{Relative}"),
	}
}

/// Include every ancestor directory of the planned directories and file parents
/// so the materialized tree, the copy creation and the plan output digest
/// agree.
fn Include_Ancestors(Directories: &mut Vec<String>, Files: &[Copy_File]) {
	let mut All: Vec<String> = Vec::new();

	for Directory in Directories.iter() {
		Push_Ancestors(Directory, &mut All);
	}

	for File in Files {
		if let Some((Parent, _)) = File.Relative.rsplit_once('/') {
			Push_Ancestors(Parent, &mut All);
		}
	}

	Directories.extend(All);
}

/// Push `Relative` and each of its parent directories in order.
fn Push_Ancestors(Relative: &str, Out: &mut Vec<String>) {
	let mut Current = String::new();

	for Segment in Relative.split('/') {
		if Segment.is_empty() {
			continue;
		}

		if !Current.is_empty() {
			Current.push('/');
		}

		Current.push_str(Segment);

		Out.push(Current.clone());
	}
}

/// Content digest of the complete materialized `app/` tree.
pub fn Output(App_Root: &Path) -> Result<String, String> {
	Output_Rows(App_Root).map(|(_, Digest)| Digest)
}

/// Sorted rows and digest of the `app/` tree one copy plan materializes.
pub(super) fn Plan_Output_Rows(
	Plan: &Copy_Plan,
) -> (Vec<(String, String)>, String) {
	let Files: BBTreeMap<String, String> = Plan
		.Files
		.iter()
		.map(|File| (File.Relative.clone(), File.Digest.clone()))
		.collect();

	let mut Rows: Vec<(String, String)> =
		Vec::with_capacity(Plan.Directories.len() + Files.len() + 1);

	Rows.push((String::from("."), String::from("directory")));

	for Directory in &Plan.Directories {
		if !Directory.is_empty() {
			Rows.push((Directory.clone(), String::from("directory")));
		}
	}

	for (Relative, SHA) in Files {
		Rows.push((Relative, SHA));
	}

	let Digest = Rows_Digest(&Rows);

	(Rows, Digest)
}

/// Sorted rows and content digest of the complete materialized `app/` tree.
pub(super) fn Output_Rows(
	App_Root: &Path,
) -> Result<(Vec<(String, String)>, String), String> {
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

	let mut Directories: Vec<String> = Vec::new();

	let mut Files: Vec<(String, PathBuf)> = Vec::new();

	Collect_Output(App_Root, "", &mut Directories, &mut Files)?;

	let Digests = ::Runtime::Pool::Ordered::Each::Fn(
		&Files,
		|Each: &(String, PathBuf)| -> Result<String, String> {
			Hosted::Digest::File::Fn(&Each.1).map_err(|Why| {
				format!("digest package app file {}: {Why}", Each.1.display())
			})
		},
	)?;

	let mut Rows: Vec<(String, String)> =
		Vec::with_capacity(Directories.len() + Files.len());

	for Directory in Directories {
		Rows.push((Directory, String::from("directory")));
	}

	for ((Relative, _), SHA) in Files.into_iter().zip(Digests) {
		Rows.push((Relative, SHA));
	}

	let Digest = Rows_Digest(&Rows);

	Ok((Rows, Digest))
}

/// Shared stage-cache output checker for the recorded `app/` root rows.
pub fn Outputs_Current(
	Outputs: &[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	let Capture: std::cell::RefCell<Option<Vec<(String, String)>>> =
		std::cell::RefCell::new(None);

	Outputs_Current_Capture(Outputs, &Capture)
}

/// Shared stage-cache output checker that also captures the current sorted
/// `app/` tree rows for per-file reuse in the same hash pass.
pub(super) fn Outputs_Current_Capture(
	Outputs: &[Hosted::Stage::Cache::Output],

	Capture: &std::cell::RefCell<Option<Vec<(String, String)>>>,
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

		match Output_Rows(At) {
			Ok((Rows, Digest)) => {
				if Digest != Each.Digest {
					State = Output_State::Changed;
				}

				if Capture.borrow().is_none() {
					*Capture.borrow_mut() = Some(Rows);
				}
			},

			Err(_) => State = Output_State::Changed,
		}
	}

	State
}

/// Content digest and sorted rows of one source file or directory tree,
/// following links as `Copy` does and refusing a directory cycle.
fn Tree_Rows(From: &Path) -> Result<Vec<(String, String)>, String> {
	let mut Directories: Vec<String> = Vec::new();

	let mut Files: Vec<(String, PathBuf)> = Vec::new();

	let mut Active: BBTreeSet<PathBuf> = BBTreeSet::new();

	Collect_Input(From, "", &mut Active, &mut Directories, &mut Files)?;

	let Digests = ::Runtime::Pool::Ordered::Each::Fn(
		&Files,
		|Each: &(String, PathBuf)| -> Result<String, String> {
			Hosted::Digest::File::Fn(&Each.1).map_err(|Why| {
				format!("digest package source {}: {Why}", Each.1.display())
			})
		},
	)?;

	let mut Rows: Vec<(String, String)> =
		Vec::with_capacity(Directories.len() + Files.len());

	for Directory in Directories {
		Rows.push((Directory, String::from("directory")));
	}

	for ((Relative, _), SHA) in Files.into_iter().zip(Digests) {
		Rows.push((Relative, SHA));
	}

	Ok(Rows)
}

/// Walk one copy input, dereferencing symbolic links and junctions and
/// refusing a directory cycle.
fn Collect_Input(
	From: &Path,

	Relative: &str,

	Active: &mut BBTreeSet<PathBuf>,

	Directories: &mut Vec<String>,

	Files: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
	let Meta = std::fs::metadata(From)
		.map_err(|Why| format!("package source {}: {Why}", From.display()))?;

	let Label = match Relative.is_empty() {
		true => String::from("."),

		false => Relative.to_string(),
	};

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

		Directories.push(Label);

		let mut Entries: Vec<PathBuf> = Vec::new();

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

			Collect_Input(&Entry, &Child, Active, Directories, Files)?;
		}

		Active.remove(&Canonical);

		Ok(())
	} else if Meta.is_file() {
		Files.push((Label, From.to_path_buf()));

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
fn Collect_Output(
	At: &Path,

	Relative: &str,

	Directories: &mut Vec<String>,

	Files: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
	let Meta = std::fs::symlink_metadata(At)
		.map_err(|Why| format!("package app entry {}: {Why}", At.display()))?;

	if super::Copy::Is_Link(&Meta) {
		return Err(format!(
			"package app entry {} is a symbolic link or junction",
			At.display()
		));
	}

	let Label = match Relative.is_empty() {
		true => String::from("."),

		false => Relative.to_string(),
	};

	if Meta.is_dir() {
		Directories.push(Label);

		let mut Entries: Vec<PathBuf> = Vec::new();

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

			Collect_Output(&Entry, &Child, Directories, Files)?;
		}

		Ok(())
	} else if Meta.is_file() {
		Files.push((Label, At.to_path_buf()));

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
pub(super) fn Rows_Digest(Rows: &[(String, String)]) -> String {
	let mut Sorted: Vec<&(String, String)> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Parts: Vec<String> = Sorted
		.iter()
		.map(|(Relative, SHA)| format!("{Relative}\t{SHA}"))
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Digest one required package input file, naming it like `Copy` does.
fn File_Digest(At: &Path, Label: &str) -> Result<String, String> {
	if !At.is_file() {
		return Err(format!("package {Label} is missing: {}", At.display()));
	}

	Hosted::Digest::File::Fn(At).map_err(|Why| {
		format!("digest package {Label} {}: {Why}", At.display())
	})
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::Stage::Cache::Output_State;

use super::Schema::Package_Source;
