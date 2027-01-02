//! # Provenance::Digest::Session::New: start one session over Root and one derived read snapshot

impl<'a> super::Struct<'a> {
	/// Start one session over `Root` and one derived read snapshot.
	pub fn New(
		Root: &'a Path,

		Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
	) -> Self {
		let Resolver = Derived_Resolver::Struct::New(Root, Snapshot);

		super::Struct {
			Inner: Hosted::Certificate::Session::Struct::New(Root, Resolver),
		}
	}
}

use crate::Provenance::Digest::Certificate::Derived_Resolver;
use std::path::Path;
