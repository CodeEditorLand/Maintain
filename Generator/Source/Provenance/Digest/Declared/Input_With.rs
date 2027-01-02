//! # Provenance::Digest::Declared::Input_With: classify and digest one declared input over one derived snapshot

/// Classify and digest one declared input, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Fn(
	Root: &Path,

	Declared: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> ModelDigest_RowRow {
	let Path = Clean(Declared);

	let Has_Glob = Path.contains('*') || Path.contains('?');

	if Path.is_empty()
		|| (!Pathish(Path) && !Has_Glob)
		|| (Path.contains(' ') && !Path.contains('/'))
	{
		return Symbolic(Path);
	}

	if Path.starts_with("Target/Knowledge.redb#") {
		if let Some(Ok((SHA, Bytes))) = Section_Digest(Root, Path, Snapshot) {
			return ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	let Full = Root.join(Path);

	if Full.is_file() {
		if let Ok((SHA, Bytes)) = File(&Full) {
			return ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Ok((SHA, Bytes)) = Directory(&Full) {
			return ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("Directory"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Has_Glob {
		if let Ok((SHA, Bytes)) = Glob(Root, Path) {
			return ModelDigest_RowRow {
				Path: Path.to_string(),

				Kind: String::from("Glob"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	match Pathish(Path) {
		true => Missing(Path),

		false => Symbolic(Path),
	}
}

use crate::Provenance::Digest::Declared::Clean::Fn as Clean;
use crate::Provenance::Digest::Declared::Missing::Fn as Missing;
use crate::Provenance::Digest::Declared::Pathish::Fn as Pathish;
use crate::Provenance::Digest::Declared::Symbolic::Fn as Symbolic;
use crate::Provenance::Digest::Section::Digest::Fn as Section_Digest;
use crate::Provenance::Digest::Tree::Directory::Fn as Directory;
use crate::Provenance::Digest::Tree::File::Fn as File;
use crate::Provenance::Digest::Tree::Glob::Fn as Glob;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
