//! # Derive::Command::Extract::Fn: Read one module's registration facts.
//!
//! ## Contract
//!
//! - `Fn`: Read one module's registration facts.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared contract.

/// Read one module's registration facts.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(Text:&str, Path:&str) -> Result<crate::Derive::Command::Project::Extraction::Struct, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(Text, Path, Extractor)
}

use crate::Derive::Editor::Parse;

use crate::Derive::Command::Project::Contribution;
use crate::Derive::Command::Project::Extraction;
use crate::Derive::Command::Project::Registration;

use crate::Derive::Command::Extract::Extractor::Struct as Extractor;

use crate::Derive::Command::Extract::Text::Fn as Text;
