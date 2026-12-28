//! # Manifest::Bare::Digits: Whether `Part` is one or more decimal digits.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Part` is one or more decimal digits.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Bare`; the parent module owns the shared contract.

/// Whether `Part` is one or more decimal digits.
pub fn Fn(Part:&str) -> bool {

	!Part.is_empty() && Part.chars().all(|Each| Each.is_ascii_digit())
}
