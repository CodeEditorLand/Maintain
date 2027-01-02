//! # DeriveHandler::Handler::Extract::Read::Join: read every handler symbol in one Rust module, resolving ARRT wires through pins or the vocabulary/channel table
//!
//! ## Contract
//!
//! - `Fn`: read every handler symbol in one Rust module, resolving ARRT wires
//!   through pins or the vocabulary/channel table.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Read`; the parent module
//!   owns the shared contract.

/// Read every handler symbol in one Rust module, resolving ARRT wires
/// through the dispatcher-derived pins or the vocabulary/channel table, and
/// treating a module with neither as a derived helper leaf.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or an ARRT export names a module
/// with no unique vocabulary/channel match and no override row.
pub fn Fn(
	Text: &str,

	Path: &str,

	Wires: &Wires,
) -> Result<Vec<crate::Handler::Project::Handler::ProjectHandlerRow>, Vec<String>>
{
	Read(Text, Path, Some(Wires))
}

use crate::Handler::{
	Extract::{Read::Read::Fn as Read, Record::Wires::RecordWires as Wires},
	Project::Handler,
};
