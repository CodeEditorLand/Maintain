//! # Derive::Implementation::Parse::CountLines: Count lines of a text that start with a prefix.
//!
//! ## Contract
//!
//! - `Fn`: Count lines of a text that start with a prefix.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the shared contract.

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Count lines of a text that start with a prefix.
pub(crate) fn Fn(Text:&str, Prefix:&str) -> usize {
	Text.lines().filter(|Line| Line.starts_with(Prefix)).count()
}
