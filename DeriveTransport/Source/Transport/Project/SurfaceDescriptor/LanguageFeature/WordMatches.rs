//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::WordMatches: whether two lowercase words match exactly or by a plural suffix
//!
//! ## Contract
//!
//! - `Fn(Left, Right) -> bool`: exact equality or equality after appending `s`
//!   or `es` to either word.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Whether two lowercase words match exactly or differ only by a trailing `s`
/// or `es`.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Left: &str,
	Right: &str,
) -> bool {
	Left == Right
		|| Left == format!("{Right}s")
		|| Left == format!("{Right}es")
		|| Right == format!("{Left}s")
		|| Right == format!("{Left}es")
}
