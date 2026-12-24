//! # Derive::Handler::Extract::Read::Join: Read every handler symbol in one Rust module, resolving ARRT wires
//!
//! ## Contract
//!
//! - `Fn`: Read every handler symbol in one Rust module, resolving ARRT wires
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Read`; the parent module owns the shared contract.

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Wires::Struct as Wires;

use crate::Derive::Handler::Extract::Read::Read::Fn as Read;

/// Read every handler symbol in one Rust module, resolving ARRT wires
/// through a vocabulary/channel table or the explicit override table, and
/// refusing a module with neither.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or an ARRT export names a module
/// with no unique vocabulary/channel match and no override row.
pub fn Fn(
	Text:&str,

	Path:&str,

	Wires:&Wires,
) -> Result<Vec<crate::Derive::Handler::Project::Handler::Struct>, Vec<String>> {
	Read(Text, Path, Some(Wires))
}
