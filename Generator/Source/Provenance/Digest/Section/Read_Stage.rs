//! # Provenance::Digest::Section::Read_Stage: canonical section bytes for one recorded stage output row

/// Canonical section bytes for one recorded stage output row when the row
/// names a `Target/Knowledge.redb#<Section>` selector; `None` for file,
/// file-section, directory and virtual rows.
pub fn Fn(
	Root: &Path,

	Output: &Hosted::Stage::Cache::Output,
) -> Option<Vec<u8>> {
	if !Output.At.starts_with("Target/Knowledge.redb#") {
		return None;
	}

	Section_Bytes(Root, &Output.At, None).and_then(Result::ok)
}

use crate::Provenance::Digest::Section::Bytes::Fn as Section_Bytes;
use std::path::Path;
