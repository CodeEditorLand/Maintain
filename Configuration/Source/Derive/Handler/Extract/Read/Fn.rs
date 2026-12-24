//! # Derive::Handler::Extract::Read::Fn: Read every handler symbol in one Rust module, deriving ARRT wires from
//!
//! ## Contract
//!
//! - `Fn`: Read every handler symbol in one Rust module, deriving ARRT wires from
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Read`; the parent module owns the shared contract.

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Read::Read::Fn as Read;

/// Read every handler symbol in one Rust module, deriving ARRT wires from
/// the module path alone.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<crate::Derive::Handler::Project::Handler::Struct>, Vec<String>> {
	Read(Text, Path, None)
}
