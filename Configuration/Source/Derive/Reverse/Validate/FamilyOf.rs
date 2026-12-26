//! # Derive::Reverse::Validate::FamilyOf: The family name for one shape union.
//!
//! ## Contract
//!
//! - `Fn`: the family name for one shape union: the first `ExtHost*` target
//!   without its prefix.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Validate`; the parent module owns the shared
//!   contract.

/// The family name for one shape union: the first `ExtHost*` target without
/// its prefix.
pub(crate) fn Fn(Shape:&str) -> String {

	let First = Shape.split('|').next().unwrap_or(Shape);

	First.strip_prefix("ExtHost").unwrap_or(First).to_string()
}
