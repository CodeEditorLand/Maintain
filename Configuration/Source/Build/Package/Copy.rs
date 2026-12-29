//! # Build::Package::Copy: materialize one package source into `app/`
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<(), String>`: materialize the typed `Package_Source`
//!   into `<packageRoot>/app/`:
//!   - validate that `appRoot` is exactly `<packageRoot>/app`, that the package
//!     root is a real directory target (never the filesystem root) and that
//!     neither `app/` nor the staging directory is a symbolic link or junction;
//!   - stage the new tree in a unique sibling `.app.staging-<id>` directory,
//!     move any previous `app/` aside to a unique `.app.previous-<id>`
//!     directory, swap the staged tree into `app/`, restore the previous tree
//!     when the swap fails, and only then remove the package's own manifest
//!     files (`BUILD.json`, `SHA256SUMS.txt`), never the package root, so a
//!     refused copy leaves the previous `app/` and its manifest files intact;
//!   - Tauri: copy the executable (`Executable_Path`, or the plan target
//!     directory plus the executable name) to `app/<exe.name>`, the node
//!     executable to `app/<node.name>`, and every resource-map source (relative
//!     to `Element/Mountain`, canonicalized under the Land root) to its mapped
//!     destination under `app/`;
//!   - Rest: copy the Rest tree (`Target_Dir`) to `app/`, then the node
//!     executable;
//!   - dereference symbolic links and junctions while copying, tracking the
//!     canonical directory chain and refusing a cycle;
//!   - refuse a missing executable, node executable, Rest tree or resource
//!     source by path; refuse a destination that is absolute, drive-qualified,
//!     backslashed or contains `.`/`..`/empty segments, and refuse an
//!     executable or node name that is not one plain file name.
//! - `MUST` use the shared `Hosted::File` owners for directory creation, file
//!   copies, removals (`Hosted::File::Port::Local::Delete`) and clearing; this
//!   module owns only the package staging policy.
//! - `MUST NOT` copy `BUILD.json` or `SHA256SUMS.txt` into `app/`: the package
//!   root manifest files are emitted after materialization.
//!
//! ## Limits
//!
//! - Copies are sequential and deterministic (resource map entries sorted by
//!   key, directory entries sorted by path).
//! - The staging and previous directories are hidden siblings under the package
//!   root; a crash before or after the swap leaves them for the next run to
//!   replace.

/// Materialize one package source into its `app/` root.
pub fn Fn(Source:&Package_Source) -> Result<(), String> {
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

	let Root_Full = std::fs::canonicalize(&Root).map_err(|Why| {
		format!("canonicalize package Land root {}: {Why}", Root.display())
	})?;

	Hosted::File::Ensure::Fn(&Package_Root)?;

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

	Hosted::File::Ensure::Fn(&Staging)?;

	if let Err(Why) = Copy_Content(Source, &Root_Full, &Staging) {
		let _ = Remove_Tree(&Staging);

		return Err(Why);
	}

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

	Ok(())
}

/// Copy the source-specific tree into the fresh staging directory.
fn Copy_Content(
	Source:&Package_Source,

	Root_Full:&Path,

	Staging:&Path,
) -> Result<(), String> {
	let mut Active:BTreeSet<PathBuf> = BTreeSet::new();

	match Source.Source.as_str() {
		"Tauri" => {
			let Executable = Source.Executable.as_ref().ok_or_else(|| {
				String::from("Tauri package source has no executable record")
			})?;

			Safe_Name(&Executable.Name, "executable")?;

			Copy_File_Checked(
				&(match &Source.Executable_Path {
					Some(Path) => PathBuf::from(Path),

					None => {
						PathBuf::from(&Source.Target_Dir).join(&Executable.Name)
					},
				}),
				&Staging.join(&Executable.Name),
				"executable",
			)?;

			Safe_Name(&Source.Node.Name, "node executable")?;

			Copy_File_Checked(
				Path::new(&Source.Node.Source),
				&Staging.join(&Source.Node.Name),
				"node executable",
			)?;

			let Map = Source.Map.as_object().ok_or_else(|| {
				String::from("package resource map is not a JSON object")
			})?;

			let Base = Root_Full.join("Element/Mountain");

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

				if !From_Full.starts_with(Root_Full) {
					return Err(format!(
						"package resource source {} for key `{Key}` is outside \
						 the Land root {}",
						From.display(),
						Root_Full.display()
					));
				}

				Copy_Tree(
					&From_Full,
					&Destination_Under(Staging, Destination)?,
					&mut Active,
				)?;
			}
		},

		"Rest" => {
			let Tree = PathBuf::from(&Source.Target_Dir);

			if !Tree.is_dir() {
				return Err(format!(
					"Rest package tree is missing: {}",
					Tree.display()
				));
			}

			Copy_Tree(&Tree, Staging, &mut Active)?;

			Safe_Name(&Source.Node.Name, "node executable")?;

			Copy_File_Checked(
				Path::new(&Source.Node.Source),
				&Staging.join(&Source.Node.Name),
				"node executable",
			)?;
		},

		Other => {
			return Err(format!(
				"package source '{Other}' is not a known package source"
			));
		},
	}

	Ok(())
}

/// Copy one file, refusing a missing source by path.
fn Copy_File_Checked(From:&Path, To:&Path, Label:&str) -> Result<(), String> {
	if !From.is_file() {
		return Err(format!("package {Label} is missing: {}", From.display()));
	}

	Hosted::File::Copy::Fn(From, To)
}

/// Copy one file or directory tree, dereferencing symbolic links and junctions
/// and refusing a directory cycle.
fn Copy_Tree(
	From:&Path,

	To:&Path,

	Active:&mut BTreeSet<PathBuf>,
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

		Hosted::File::Ensure::Fn(To)?;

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

			Copy_Tree(&Entry, &To.join(Name), Active)?;
		}

		Active.remove(&Canonical);

		Ok(())
	} else if Meta.is_file() {
		Hosted::File::Copy::Fn(From, To)
	} else {
		Err(format!(
			"package source {} is neither a file nor a directory",
			From.display()
		))
	}
}

/// Validate and join one mapped destination under the staging app root.
fn Destination_Under(
	Staging:&Path,

	Destination:&str,
) -> Result<PathBuf, String> {
	let Relative = Safe_Relative(Destination)?;

	let Full = Staging.join(&Relative);

	if !Full.starts_with(Staging) {
		return Err(format!(
			"package destination `{Destination}` escapes the app root {}",
			Staging.display()
		));
	}

	Ok(Full)
}

/// Validate one relative destination path: forward slashes, no drive, no
/// absolute root, no empty/`.`/`..` segments and no backslashes.
fn Safe_Relative(Destination:&str) -> Result<PathBuf, String> {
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
fn Safe_Name(Name:&str, Label:&str) -> Result<(), String> {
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
fn Remove_File(At:&Path) -> Result<(), String> {
	match std::fs::symlink_metadata(At) {
		Ok(Meta) if Meta.is_file() => {
			Local::Struct::New()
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
fn Remove_Tree(At:&Path) -> Result<(), String> {
	match std::fs::symlink_metadata(At) {
		Ok(Meta) => {
			if Is_Link(&Meta) {
				return Err(format!(
					"refuse to remove symbolic link or junction {}",
					At.display()
				));
			}

			Local::Struct::New()
				.Delete(At, Meta.is_dir())
				.map_err(|Why| format!("remove {}: {Why}", At.display()))
		},

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Err(Why) => Err(format!("stat {}: {Why}", At.display())),
	}
}

/// Whether one metadata record describes a symbolic link or Windows junction.
pub(super) fn Is_Link(Meta:&std::fs::Metadata) -> bool {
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
	collections::BTreeSet,
	fmt::Write as _,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

use Hosted::File::Port::{Local, Provider::Trait as _};

use super::Schema::{Manifest_File, Package_Source, Sums_File};

static NEXT:AtomicU64 = AtomicU64::new(0);
