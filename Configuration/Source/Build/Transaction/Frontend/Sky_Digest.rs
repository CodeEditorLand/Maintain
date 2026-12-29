//! # Build::Transaction::Frontend::Sky_Digest: content digest of the built Sky pages
//!
//! ## Contract
//!
//! - `Fn(Sky) -> Option<String>`: content digest of the built Sky pages tree
//!   (`Element/Sky/Target`): sorted forward-slashed relative paths and
//!   per-file content digests under `land-frontend-sky/1`. `None` when the tree
//!   is absent or empty.
//! - `From_Rows(&[Hosted::Stage::Cache::Output]) -> String`: the same digest
//!   computed from recorded cache rows (`At` relative to `Sky`, `Digest` the
//!   file SHA-256) in sorted path order, so a marker can prove its recorded
//!   Sky digest matches its file rows without re-reading the tree.
//! - `Relative_Files(Sky) -> Vec<String>`: sorted forward-slashed relative file
//!   paths below `Sky`; empty when the tree is absent or has no files.
//!
//! ## Limits
//!
//! - Directory entries are not part of the digest; only regular-file paths and
//!   content digests are. An unreadable file is skipped by `Fn`, so `Fn` and
//!   `From_Rows` agree only for a tree whose files were readable when captured.

/// Format tag of the Sky pages digest.
const TAG:&str = "land-frontend-sky/1";

/// Content digest of the built Sky pages tree (`Element/Sky/Target`): sorted
/// relative paths and per-file content digests. `None` when the tree is absent
/// or empty. The tree is the ~6 MB Astro page shell, so hashing it is cheap
/// and lets a repair skip the Sky build when only the materialized frontend
/// was lost.
pub(crate) fn Fn(Sky:&std::path::Path) -> Option<String> {
	let Files = Relative_Files(Sky);

	if Files.is_empty() {
		return None;
	}

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	for Rel in &Files {
		let Ok(Bytes) = std::fs::read(Sky.join(Rel)) else {
			continue;
		};

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material
			.extend_from_slice(Hosted::Digest::Bytes::Fn(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// The digest of recorded Sky pages rows: sorted relative paths and their
/// content digests under the same material as `Fn`.
pub(crate) fn From_Rows(
	Files:&[Hosted::Stage::Cache::Output],
) -> String {
	let mut Sorted:Vec<&Hosted::Stage::Cache::Output> = Files.iter().collect();

	Sorted.sort_by(|Left, Right| Left.At.cmp(&Right.At));

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	for Each in Sorted {
		Material.extend_from_slice(Each.At.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Each.Digest.as_bytes());

		Material.push(b'\n');
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// Sorted forward-slashed relative file paths below `Sky`.
pub(crate) fn Relative_Files(Sky:&std::path::Path) -> Vec<String> {
	if !Sky.is_dir() {
		return Vec::new();
	}

	let mut Files:Vec<String> = Vec::new();

	Collect(Sky, Sky, &mut Files);

	Files.sort();

	Files
}

/// Collect file paths relative to `Root` with forward-slash separators.
fn Collect(Root:&std::path::Path, Dir:&std::path::Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Is_Directory = std::fs::symlink_metadata(&Path)
			.map(|Meta| Meta.is_dir())
			.unwrap_or(false);

		if Is_Directory {
			Collect(Root, &Path, Out);
		} else if let Ok(Rel) = Path.strip_prefix(Root) {
			Out.push(Hosted::Path::Slash::Fn(&Rel.to_string_lossy()));
		}
	}
}
