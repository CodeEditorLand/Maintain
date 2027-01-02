//! # Provenance::Digest::Section::Digest: canonical digest of a Target/Knowledge.redb section input row

/// Canonical digest of a `Target/Knowledge.redb#<Section>` input row whose
/// owning reader defines a stable section digest: the protocol fact, the
/// contribution fact, the Tauri configuration fact, the VS Code schema fact,
/// every typed `Store` family table named by a `<Family>.<Table>` selector,
/// the Editor row of the derivation plan table and the contribution graph's
/// typed store tables. Every other row falls through to the canonical
/// `Hosted::Digest::Tree` verifier.
pub(in crate::Provenance::Digest) fn Fn(
	Root: &Path,

	Path: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Option<Result<(String, u64), String>> {
	Section_Bytes(Root, Path, Snapshot).map(|Bytes| {
		Bytes.map(|Bytes| {
			(Hosted::Digest::Bytes::Fn(&Bytes), Bytes.len() as u64)
		})
	})
}

use crate::Provenance::Digest::Section::Bytes::Fn as Section_Bytes;
use std::path::Path;
