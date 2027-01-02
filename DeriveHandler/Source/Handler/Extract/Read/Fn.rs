//! # DeriveHandler::Handler::Extract::Read::Fn: read every handler symbol in one Rust module, deriving ARRT wires from the module path alone
//!
//! ## Contract
//!
//! - `Fn`: read every handler symbol in one Rust module, deriving ARRT wires
//!   from the module path alone.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Read`; the parent module
//!   owns the shared contract.

/// Read every handler symbol in one Rust module, deriving ARRT wires from
/// the module path alone.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Vec<crate::Handler::Project::Handler::ProjectHandlerRow>, Vec<String>>
{
	Read(Text, Path, None)
}

use crate::Handler::{Extract::Read::Read::Fn as Read, Project::Handler};
