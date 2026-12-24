//! # Derive::SkyChannel::Extract::Listen::TypeScript: Read every listener use in one TypeScript module.
//!
//! ## Contract
//!
//! - `Fn`: read every listener use in one TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

use crate::Derive::Channel::Project::Event;
use crate::Derive::Editor::Parse;
use crate::Derive::SkyChannel::Extract::Listen::TypeScriptExtractor::Struct as TypeScriptExtractor;
use crate::Derive::SkyChannel::Project::Listen;

/// Read every listener use in one TypeScript module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Listen::Struct>, Vec<String>> {
	Parse::Fn::Fn(Text, Path, TypeScriptExtractor { Events, File:Path })
}
