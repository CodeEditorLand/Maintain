//! # Provenance::Digest::Section::Restore_Stage: restore one recorded derived section output from verified canonical bytes

/// Restore one recorded `Target/Knowledge.redb#Derived<Kind>` section output
/// from verified canonical section bytes.
///
/// Decodes the canonical row text back into typed `Store::Derived::Row` rows,
/// requires the decoded rows to re-encode to exactly `Bytes` (so an ambiguous
/// or lossy text encoding is refused instead of reused), replaces the whole
/// kind through `Store::Derived::Replace`, and re-reads the section digest to
/// require equality with `Output.Digest`. Any failure returns `false` so the
/// stage misses and re-derives. Other section selectors (family tables,
/// upstream facts and build-plan selectors) have no typed restore hook here
/// and stay local-verified.
pub fn Fn(
	Root: &Path,

	Output: &Hosted::Stage::Cache::Output,

	Bytes: &[u8],
) -> bool {
	if Hosted::Digest::Bytes::Fn(Bytes) != Output.Digest {
		return false;
	}

	let Some(Section) = Output.At.strip_prefix("Target/Knowledge.redb#") else {
		return false;
	};

	let Some(Name) = Section.strip_prefix("Derived") else {
		return false;
	};

	if let Some(Ok(Current)) = Section_Bytes(Root, &Output.At, None) {
		if Hosted::Digest::Bytes::Fn(&Current) == Output.Digest {
			return false;
		}
	}

	let Some(Kind) = Store::Derived::Kind::All()
		.into_iter()
		.find(|Kind| Kind.Name() == Name)
	else {
		return false;
	};

	let Some(Rows) = Decode_Derived_Rows(Kind, Bytes) else {
		return false;
	};

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store.parent() {
		if std::fs::create_dir_all(Parent).is_err() {
			return false;
		}
	}

	if Store::Derived::Replace::Fn(&Store, Kind, &Rows).is_err() {
		return false;
	}

	match Section_Bytes(Root, &Output.At, None) {
		Some(Ok(Current)) => {
			Hosted::Digest::Bytes::Fn(&Current) == Output.Digest
		},

		_ => false,
	}
}

use crate::Provenance::Digest::Section::Bytes::Fn as Section_Bytes;
use crate::Provenance::Digest::Section::Decode_Derived_Rows::Fn as Decode_Derived_Rows;
use std::path::Path;
