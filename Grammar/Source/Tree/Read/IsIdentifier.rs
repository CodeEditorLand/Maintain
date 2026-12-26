//! # Grammar::Tree::Read::IsIdentifier: whether a name is a plain Rust identifier
//!
//! ## Contract
//!
//! - `Fn(Name:&str) -> bool`: whether `Name` is a plain Rust identifier (not a
//!   raw identifier).
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Read`; the parent module owns the shared
//!   contract.

/// Whether `Name` is a plain Rust identifier (not a raw identifier).
pub(crate) fn Fn(Name:&str) -> bool {

	!Name.is_empty()

		&& !Name.starts_with("r#")

		&& syn::parse_str::<Ident>(Name).is_ok()
}

use syn::Ident;
