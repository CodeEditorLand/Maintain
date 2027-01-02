//! # Build::Package::Copy: materialize one package source into `app/`
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<(), String>`: materialize the typed `Package_Source`
//!   into `<packageRoot>/app/` from the content-addressed `Digest::Plan`:
//!   - validate that `appRoot` is exactly `<packageRoot>/app`, that the package
//!     root is a real directory target (never the filesystem root) and that
//!     neither `app/` nor the staging directory is a symbolic link or junction;
//!   - stage the new tree in a unique sibling `.app.staging-<id>` directory,
//!     reuse every unchanged file whose digest matches the existing `app/` file
//!     by hardlinking it into the staging tree (falling back to a copy when the
//!     filesystem refuses a link), copy only changed or new files from their
//!     source paths, omit deleted source files so the swap drops them, create
//!     every planned directory including empty ones, move any previous `app/`
//!     aside to a unique `.app.previous-<id>` directory, swap the staged tree
//!     into `app/`, restore the previous tree when the swap fails, and only
//!     then remove the package's own manifest files (`BUILD.json`,
//!     `SHA256SUMS.txt`), never the package root, so a refused copy leaves the
//!     previous `app/` and its manifest files intact;
//!   - Tauri: the executable (`Executable_Path`, or the plan target directory
//!     plus the executable name) is bound to `app/<exe.name>`, the node
//!     executable to `app/<node.name>`, and every resource-map source (relative
//!     to `Element/Mountain`, canonicalized under the Land root) to its mapped
//!     destination under `app/`;
//!   - Rest: the Rest tree (`Target_Dir`) is bound to `app/`, then the node
//!     executable to `app/<node.name>`;
//!   - dereference symbolic links and junctions while planning and copying,
//!     tracking the canonical directory chain and refusing a cycle;
//!   - refuse a missing executable, node executable, Rest tree or resource
//!     source by path; refuse a destination that is absolute, drive-qualified,
//!     backslashed or contains `.`/`..`/empty segments, and refuse an
//!     executable or node name that is not one plain file name.
//! - `Materialize(Source, Plan, Existing) -> Result<Stats, String>`: the same
//!   staged atomic swap for an already computed `Digest::Copy_Plan` and the
//!   previous `app/` file digests; `Fn_With_Plan` computes both and returns the
//!   per-file `Reused`/`Copied`/`Removed` counts with the plan.
//! - `MUST` use the shared `Hosted::File` owners for directory creation, file
//!   copies, removals (`Hosted::File::Port::Local::Delete`) and clearing; this
//!   module owns only the package staging policy and the hardlink reuse
//!   fallback (`std::fs::hard_link` when available, `Hosted::File::Writes::Copy`
//!   otherwise).
//! - `MUST NOT` copy `BUILD.json` or `SHA256SUMS.txt` into `app/`: the package
//!   root manifest files are emitted after materialization.
//!
//! ## Limits
//!
//! - Copies are sequential and deterministic (resource map entries sorted by
//!   key, directory entries sorted by path, plan files sorted by destination).
//! - The staging and previous directories are hidden siblings under the package
//!   root; a crash before or after the swap leaves them for the next run to
//!   replace.

/// Per-file outcome of one incremental copy materialization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Stats {
	/// Unchanged files hardlinked from the previous `app/` tree.
	pub(super) Reused: usize,

	/// Changed or new files copied from the package source.
	pub(super) Copied: usize,

	/// Previous `app/` files absent from the new source and dropped by the
	/// swap.
	pub(super) Removed: usize,

	/// Bytes of reused `app/` files.
	pub(super) Reused_Bytes: u64,

	/// Bytes of copied `app/` files.
	pub(super) Copied_Bytes: u64,
}

/// Materialize one package source into its `app/` root.
pub fn Fn(Source: &Package_Source) -> Result<(), String> {
	Fn_With_Plan(Source).map(|_| ())
}

/// Materialize one package source and report the plan and per-file counts.
pub(super) fn Fn_With_Plan(
	Source: &Package_Source,
) -> Result<(Stats, super::Digest::Copy_Plan), String> {
	let Plan = super::Digest::Plan(Source)?;

	let Existing = Existing_Files(Path::new(&Source.App_Root));

	let Stats = Materialize(Source, &Plan, &Existing)?;

	Ok((Stats, Plan))
}

/// Files currently materialized under `app/` with their lowercase SHA-256.
pub(super) fn Existing_Files(App_Root: &Path) -> BBTreeMap<String, String> {
	let Ok(Meta) = std::fs::symlink_metadata(App_Root) else {
		return BBTreeMap::new();
	};

	if Is_Link(&Meta) || !Meta.is_dir() {
		return BBTreeMap::new();
	}

	match super::Digest::Output_Rows(App_Root) {
		Ok((Rows, _)) => {
			Rows.into_iter()
				.filter(|(_, SHA)| SHA.as_str() != "directory")
				.collect()
		},

		Err(_) => BBTreeMap::new(),
	}
}

/// Materialize one package source with a content-addressed copy plan, reusing
/// unchanged existing files and atomically swapping the staged tree into place.
pub(super) fn Materialize(
	Source: &Package_Source,

	Plan: &super::Digest::Copy_Plan,

	Existing: &BBTreeMap<String, String>,
) -> Result<Stats, String> {
	let Package_Root = PathBuf::from(&Source.Package_Root);

	let App_Root = PathBuf::from(&Source.App_Root);

	if Package_Root.as_os_str().is_empty() || App_Root.as_os_str().is_empty() {
		return Err(String::from(
			"package root and app root must both be non-empty paths",
		));
	}

	if Package_Root.file_name().is_none() {
		return Err(format!(
			"package root {} is not a package directory",
			Package_Root.display()
		));
	}

	if App_Root != Package_Root.join("app") {
		return Err(format!(
			"package app root {} is not <packageRoot>/app for {}",
			App_Root.display(),
			Package_Root.display()
		));
	}

	let Root = PathBuf::from(&Source.Land_Root);

	std::fs::canonicalize(&Root).map_err(|Why| {
		format!("canonicalize package Land root {}: {Why}", Root.display())
	})?;

	Hosted::File::Writes::Ensure::Fn(&Package_Root)?;

	if let Ok(Meta) = std::fs::symlink_metadata(&App_Root) {
		if Is_Link(&Meta) {
			return Err(format!(
				"package app root {} is a symbolic link or junction; refusing to \
				 replace it",
				App_Root.display()
			));
		}
	}

	let ID = format!(
		"{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	);

	let Staging = Package_Root.join(format!(".app.staging-{ID}"));

	let Previous = Package_Root.join(format!(".app.previous-{ID}"));

	Remove_Tree(&Staging)?;

	Hosted::File::Writes::Ensure::Fn(&Staging)?;

	let Built = (|| -> Result<Stats, String> {
		for Directory in &Plan.Directories {
			if Directory.is_empty() {
				continue;
			}

			Hosted::File::Writes::Ensure::Fn(&Staging.join(Directory))?;
		}

		let Planned: BBTreeSet<&str> =
			Plan.Files.iter().map(|Each| Each.Relative.as_str()).collect();

		let Removed = Existing
			.keys()
			.filter(|Each| !Planned.contains(Each.as_str()))
			.count();

		let mut Reused = 0usize;

		let mut Copied = 0usize;

		let mut Reused_Bytes = 0u64;

		let mut Copied_Bytes = 0u64;

		for Entry in &Plan.Files {
			let To = Staging.join(&Entry.Relative);

			match std::fs::symlink_metadata(&To) {
				Ok(Meta) if Meta.is_file() && !Is_Link(&Meta) => {
					std::fs::remove_file(&To).map_err(|Why| {
						format!("remove {}: {Why}", To.display())
					})?;
				},

				Ok(_) => {
					return Err(format!(
						"refuse to replace non-file package path {}",
						To.display()
					));
				},

				Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {},

				Err(Why) => {
					return Err(format!("stat {}: {Why}", To.display()));
				},
			}

			if let Some(Parent) = To.parent() {
				if !Parent.as_os_str().is_empty() {
					Hosted::File::Writes::Ensure::Fn(Parent)?;
				}
			}

			let Existing_Path = App_Root.join(&Entry.Relative);

			let Reusable = Existing
				.get(&Entry.Relative)
				.is_some_and(|SHA| SHA.eq_ignore_ascii_case(&Entry.Digest))
				&& match std::fs::symlink_metadata(&Existing_Path) {
					Ok(Meta) => Meta.is_file() && !Is_Link(&Meta),

					Err(_) => false,
				};

			if Reusable && std::fs::hard_link(&Existing_Path, &To).is_ok() {
				Reused += 1;

				Reused_Bytes += std::fs::metadata(&Existing_Path)
					.map(|Meta| Meta.len())
					.unwrap_or(0);

				continue;
			}

			Hosted::File::Writes::Copy::Fn(&Entry.Source, &To)?;

			Copied += 1;

			Copied_Bytes +=
				std::fs::metadata(&To).map(|Meta| Meta.len()).unwrap_or(0);
		}

		Ok(Stats { Reused, Copied, Removed, Reused_Bytes, Copied_Bytes })
	})();

	let Stats = match Built {
		Ok(Stats) => Stats,

		Err(Why) => {
			let _ = Remove_Tree(&Staging);

			return Err(Why);
		},
	};

	// The new tree is complete. Move any existing `app/` aside first so a
	// refused swap can restore it, and remove the old manifest files only
	// after the new `app/` is in place: a refused copy therefore leaves the
	// previous package and its manifests intact.
	let Has_App = match std::fs::symlink_metadata(&App_Root) {
		Ok(_) => true,

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => false,

		Err(Why) => {
			let _ = Remove_Tree(&Staging);

			return Err(format!("stat {}: {Why}", App_Root.display()));
		},
	};

	if let Err(Why) = Remove_Tree(&Previous) {
		let _ = Remove_Tree(&Staging);

		return Err(Why);
	}

	if Has_App {
		if let Err(Why) = std::fs::rename(&App_Root, &Previous) {
			let _ = Remove_Tree(&Staging);

			return Err(format!(
				"move previous package app root {} aside: {Why}",
				App_Root.display()
			));
		}
	}

	if let Err(Why) = std::fs::rename(&Staging, &App_Root) {
		let mut Detail = format!(
			"replace package app root {} with {}: {Why}",
			App_Root.display(),
			Staging.display()
		);

		if Has_App {
			if let Err(Restore) = std::fs::rename(&Previous, &App_Root) {
				let _ = write!(
					Detail,
					"; restore previous app root from {}: {Restore}",
					Previous.display()
				);
			}
		}

		let _ = Remove_Tree(&Staging);

		return Err(Detail);
	}

	if Has_App {
		let _ = Remove_Tree(&Previous);
	}

	Remove_File(&Package_Root.join(Manifest_File))?;

	Remove_File(&Package_Root.join(Sums_File))?;

	Ok(Stats)
}

/// Validate one relative destination path: forward slashes, no drive, no
/// absolute root, no empty/`.`/`..` segments and no backslashes.
pub(super) fn Safe_Relative(Destination: &str) -> Result<PathBuf, String> {
	if Destination.is_empty()
		|| Destination.contains('\\')
		|| Destination.contains(':')
		|| Destination.starts_with('/')
	{
		return Err(format!(
			"package destination `{Destination}` is not a safe relative path"
		));
	}

	let mut Out = PathBuf::new();

	for Segment in Destination.split('/') {
		if Segment.is_empty() || Segment == "." || Segment == ".." {
			return Err(format!(
				"package destination `{Destination}` is not a safe relative path"
			));
		}

		Out.push(Segment);
	}

	Ok(Out)
}

/// Validate one plain file name under `app/`.
pub(super) fn Safe_Name(Name: &str, Label: &str) -> Result<(), String> {
	if Name.is_empty()
		|| Name == "."
		|| Name == ".."
		|| Name.contains('/')
		|| Name.contains('\\')
		|| Name.contains(':')
	{
		return Err(format!(
			"package {Label} name `{Name}` is not a plain file name"
		));
	}

	Ok(())
}

/// Remove one regular file when present, refusing a directory or link.
fn Remove_File(At: &Path) -> Result<(), String> {
	match std::fs::symlink_metadata(At) {
		Ok(Meta) if Meta.is_file() => {
			Local::PortLocal::New()
				.Delete(At, false)
				.map_err(|Why| format!("remove {}: {Why}", At.display()))
		},

		Ok(_) => {
			Err(format!(
				"refuse to remove non-file package path {}",
				At.display()
			))
		},

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Err(Why) => Err(format!("stat {}: {Why}", At.display())),
	}
}

/// Remove one directory tree or file when present, refusing a symbolic link or
/// junction so a link target is never deleted.
fn Remove_Tree(At: &Path) -> Result<(), String> {
	match std::fs::symlink_metadata(At) {
		Ok(Meta) => {
			if Is_Link(&Meta) {
				return Err(format!(
					"refuse to remove symbolic link or junction {}",
					At.display()
				));
			}

			Local::PortLocal::New()
				.Delete(At, Meta.is_dir())
				.map_err(|Why| format!("remove {}: {Why}", At.display()))
		},

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Err(Why) => Err(format!("stat {}: {Why}", At.display())),
	}
}

/// Whether one metadata record describes a symbolic link or Windows junction.
pub(super) fn Is_Link(Meta: &std::fs::Metadata) -> bool {
	let Kind = Meta.file_type();

	if Kind.is_symlink() {
		return true;
	}

	#[cfg(windows)]
	{
		if std::os::windows::fs::FileTypeExt::is_symlink_dir(&Kind) {
			return true;
		}
	}

	false
}

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::File::Port::{Local, Provider::PortProvider as _};

use super::Schema::{Manifest_File, Package_Source, Sums_File};

static NEXT: AtomicU64 = AtomicU64::new(0);
