//! # Provenance::Digest::Section::JSON_Rows: canonical JSON bytes of one typed store row list

/// Canonical JSON bytes of one typed store row list.
pub(super) fn Fn<T: serde::Serialize>(
	Rows: Result<Vec<T>, String>,
) -> Result<Vec<u8>, String> {
	Rows.and_then(|Rows| {
		serde_json::to_vec(&Rows).map_err(|Why| Why.to_string())
	})
}
