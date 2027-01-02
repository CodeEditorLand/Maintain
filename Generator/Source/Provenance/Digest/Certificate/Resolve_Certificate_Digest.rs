//! # Provenance::Digest::Certificate::Resolve_Certificate_Digest: resolve one certificate digest row

pub(super) fn Fn(
	Row: &Hosted::Certificate::DigestRow,

	Digests: &Option<BBTreeMap<String, String>>,

	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Option<Result<(String, u64), String>> {
	if Row.Kind == "Glob" {
		return Digests
			.as_ref()?
			.get(&Row.Path)
			.map(|SHA| Ok((SHA.clone(), 0)));
	}

	if Row.Kind == "File" || Row.Kind == "Section" {
		if let Some(Value) = Section_Digest(Root, &Row.Path, Snapshot) {
			return Some(Value);
		}
	}

	None
}

use bbtree::unsync::BBTreeMap;
use crate::Provenance::Digest::Section::Digest::Fn as Section_Digest;
use std::path::Path;
