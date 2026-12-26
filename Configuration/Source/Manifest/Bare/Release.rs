//! # Manifest::Bare::Release: Whether one character of a release tail is allowed to appear in it.
//!
//! ## Contract
//!
//! - `Fn`: Whether one character of a release tail is allowed to appear in it.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Bare`; the parent module owns the shared contract.

/// Whether one character of a release tail is allowed to appear in it.
pub fn Fn(Each:char) -> bool {

	Each.is_ascii_alphanumeric() || Each == '.' || Each == '-'
}
