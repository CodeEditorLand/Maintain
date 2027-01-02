//! # Provenance::Digest::Session::New: start one session over Root and one derived read snapshot

impl<'a> super::Struct<'a> {
	/// Start one session over `Root` and one derived read snapshot.
	pub fn New(
		Root: &'a Path,

		Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
	) -> Self {
		Hosted::Scan::Cache::Bind(Root);

		let Persistent = match Hosted::Cache::Enabled::Fn() {
			true => {
				Some(Hosted::Derivation::Incremental::Policy::With_Root(
					Hosted::Cache::Layout::Resolve(
						Root,
						Hosted::Cache::Layout::Kind::Scan,
					),
				))
			},

			false => None,
		};

		super::Struct {
			Root,

			Snapshot,

			Persistent,

			Inputs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Outputs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Files: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Directories: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Globs: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Sections: std::sync::Mutex::new(bbtree::unsync::BBTreeMap::new()),

			Certificate_Rows: std::sync::Mutex::new(
				bbtree::unsync::BBTreeMap::new(),
			),

			Knowledge_DCE: std::sync::OnceLock::new(),
		}
	}
}

use std::path::Path;
