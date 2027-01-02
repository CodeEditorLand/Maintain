//! # Provenance::Digest::Section::Open_Derived_Snapshot: open one derived read snapshot when the store file exists

/// Open one derived read snapshot when the store file exists; `None` when it
/// is absent or cannot be opened so callers keep the per-kind error path.
pub fn Fn(
	Root: &Path,
) -> Option<Store::Derived::Read::Snapshot::ReadSnapshotType> {
	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	match Store.is_file() {
		true => Store::Derived::Read::Snapshot::Fn(&Store).ok(),

		false => None,
	}
}

use std::path::Path;
