//! # Derive::Discard::Extract::Path_Ends: Whether one path ends with the given segment tail.
//!
//! ## Contract
//!
//! - `Fn`: Whether one path ends with the given segment tail.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared
//!   contract.

/// Whether one path ends with the given segment tail.
pub(crate) fn Fn(Path:&syn::Path, Tail:&[&str]) -> bool {

	let Count = Path.segments.len();

	if Count < Tail.len() {
		return false;
	}

	Path.segments
		.iter()
		.skip(Count - Tail.len())
		.zip(Tail.iter())
		.all(|(Segment, Name)| Segment.ident.to_string() == *Name)
}
