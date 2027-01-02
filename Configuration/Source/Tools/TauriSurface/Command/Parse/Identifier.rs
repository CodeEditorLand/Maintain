//! # Tools::TauriSurface::Command::Parse::Identifier: whether `Name` is a plain ASCII Rust identifier.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Name` is a plain ASCII Rust identifier.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Whether `Name` is a plain ASCII Rust identifier.
pub(in crate::Tools::TauriSurface) fn Fn(Name: &str) -> bool {
	let mut Chars = Name.chars();

	let Some(First) = Chars.next() else {
		return false;
	};

	if !(First.is_ascii_alphabetic() || First == '_') {
		return false;
	}

	Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}
