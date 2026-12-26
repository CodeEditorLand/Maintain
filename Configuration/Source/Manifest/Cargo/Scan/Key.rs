//! # Manifest::Cargo::Scan::Key: Whether `Name` is a dependency key rather than prose or a header.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Name` is a dependency key rather than prose or a header.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// Whether `Name` is a dependency key rather than prose or a header.
pub fn Fn(Name:&str) -> bool {

	!Name.is_empty()

		&& Name.chars().all(|Each| {
			Each.is_ascii_alphanumeric()

				|| Each == '_'
				|| Each == '.'
				|| Each == '-'
		})
}
