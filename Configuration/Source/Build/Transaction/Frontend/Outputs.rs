//! # Build::Transaction::Frontend::Outputs: frontend metadata digest and Sky pages archive
//!
//! ## Contract
//!
//! - `Fn(Output) -> Option<String>`: metadata manifest digest of the
//!   materialized frontend tree: every entry's normalized relative path, kind
//!   (`d` directory, `f` file) and, for files, byte length, folded in sorted
//!   path order. `None` when the root is missing or is not a directory.
//! - `Capture_Sky(Manager, Sky) -> Option<(String,
//!   Vec<Hosted::Stage::Cache::Output>)>`: read every built Sky pages file
//!   below `Sky` (`Element/Sky/Target`), store its verified content-addressed
//!   object through `Hosted::Stage::Cache::Store_Object` under the manager
//!   root, and return the recorded Sky digest and sorted file rows. `None` when
//!   the tree is absent or empty, an object cannot be stored, or the recorded
//!   rows disagree with a fresh tree digest.
//! - `Restore_Sky(Manager, Sky, Marker) -> bool`: restore missing or altered
//!   Sky page files from verified objects through write-if-changed
//!   (`Hosted::Stage::Cache::Restore`), remove stale extra files below `Sky`
//!   that the marker does not name, and answer whether the restored tree's
//!   `Sky_Digest::Fn` equals the marker's recorded Sky digest. A corrupt,
//!   missing or incomplete archive is `false` so the caller falls through to
//!   `Full`.
//! - `Remove_Stale(Sky, Rows) -> u64`: delete files below `Sky` whose
//!   forward-slashed relative path is not named by `Rows`; returns the count.
//!
//! ## Limits
//!
//! - Only file bytes are stored as content-addressed objects; directories are
//!   recreated as parents by the atomic writer. The marker is advisory state:
//!   an actor that rewrites both the recorded rows and the Sky digest
//!   consistently can still claim a different tree, so restore always
//!   re-verifies the actual restored tree digest before trusting it.

/// Format tag of the output manifest digest.
const TAG:&str = "land-frontend-outputs/1";

/// Digest of the output tree's metadata manifest: every entry's normalized
/// relative path, kind (`d` directory, `f` file) and, for files, byte length,
/// folded in sorted path order. `None` when the root is missing or is not a
/// directory.
///
/// This is a validity check, not a content digest: walking the ~39k-entry
/// `Target/frontend` tree is cheap, while re-hashing its 1.6 GB is not.
pub(crate) fn Fn(Output:&std::path::Path) -> Option<String> {
	if !std::fs::symlink_metadata(Output).ok()?.is_dir() {
		return None;
	}

	let mut Entries:Vec<(String, String)> = Vec::new();

	Walk(Output, Output, &mut Entries);

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	for (_, Line) in &Entries {
		Material.extend_from_slice(Line.as_bytes());

		Material.push(0);
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// Capture the built Sky pages tree as verified content-addressed objects and
/// return its recorded digest and file rows, or `None` when the tree is absent,
/// empty, unstorable or inconsistent with a fresh tree digest.
pub(crate) fn Capture_Sky(
	Manager:&Hosted::Cache::Manager::Manager,

	Sky:&std::path::Path,
) -> Option<(String, Vec<Hosted::Stage::Cache::Output>)> {
	let Files = Sky_Digest::Relative_Files(Sky);

	if Files.is_empty() {
		return None;
	}

	let mut Rows:Vec<Hosted::Stage::Cache::Output> =
		Vec::with_capacity(Files.len());

	for Rel in Files {
		let Bytes = std::fs::read(Sky.join(&Rel)).ok()?;

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		if !Hosted::Stage::Cache::Store_Object(Manager, &Digest, &Bytes) {
			return None;
		}

		Rows.push(Hosted::Stage::Cache::Output { At:Rel, Digest });
	}

	let Recorded = Sky_Digest::From_Rows(&Rows);

	(Sky_Digest::Fn(Sky).as_deref() == Some(Recorded.as_str()))
		.then_some((Recorded, Rows))
}

/// Restore the Sky pages tree named by `Marker` from verified objects and
/// verify the restored tree digest equals the recorded Sky digest.
pub(crate) fn Restore_Sky(
	Manager:&Hosted::Cache::Manager::Manager,

	Sky:&std::path::Path,

	Marker:&Record,
) -> bool {
	if Marker.Sky == "-" || Marker.Sky_Files.is_empty() {
		return false;
	}

	if Sky_Digest::From_Rows(&Marker.Sky_Files) != Marker.Sky {
		return false;
	}

	let _ = Hosted::Stage::Cache::Restore(Manager, Sky, &Marker.Sky_Files);

	let _ = Remove_Stale(Sky, &Marker.Sky_Files);

	Sky_Digest::Fn(Sky).as_deref() == Some(Marker.Sky.as_str())
}

/// Remove files below `Sky` not named by `Rows`; returns how many were removed.
pub(crate) fn Remove_Stale(
	Sky:&std::path::Path,

	Rows:&[Hosted::Stage::Cache::Output],
) -> u64 {
	let Allowed:std::collections::BTreeSet<&str> =
		Rows.iter().map(|Each| Each.At.as_str()).collect();

	let mut Removed = 0u64;

	Prune(Sky, Sky, &Allowed, &mut Removed);

	Removed
}

/// Walk `Dir`, deleting files whose root-relative path is not allowed.
fn Prune(
	Root:&std::path::Path,

	Dir:&std::path::Path,

	Allowed:&std::collections::BTreeSet<&str>,

	Removed:&mut u64,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
			continue;
		};

		if Meta.is_dir() {
			Prune(Root, &Path, Allowed, Removed);
		} else {
			let Ok(Rel) = Path.strip_prefix(Root) else {
				continue;
			};

			let Rel = Hosted::Path::Slash::Fn(&Rel.to_string_lossy());

			if !Allowed.contains(Rel.as_str())
				&& std::fs::remove_file(&Path).is_ok()
			{
				*Removed += 1;
			}
		}
	}
}

/// Collect `(relative path, manifest line)` for one directory tree.
fn Walk(
	Root:&std::path::Path,

	Dir:&std::path::Path,

	Out:&mut Vec<(String, String)>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
			continue;
		};

		let Ok(Rel) = Path.strip_prefix(Root) else {
			continue;
		};

		let Rel = Hosted::Path::Slash::Fn(&Rel.to_string_lossy());

		if Meta.is_dir() {
			Out.push((Rel.clone(), format!("d\0{Rel}")));

			Walk(Root, &Path, Out);
		} else {
			Out.push((Rel.clone(), format!("f\0{Rel}\0{}", Meta.len())));
		}
	}
}

use super::{Marker::Marker as Record, Sky_Digest};
