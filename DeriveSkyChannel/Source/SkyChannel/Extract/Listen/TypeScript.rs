//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScript: Read every listener use in one TypeScript module.
//!
//! ## Contract
//!
//! - `Fn`: read every listener use in one TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

/// Read every listener use in one TypeScript module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(
	Text:&str,

	Path:&str,

	Events:&[Event::ProjectEventRow],
) -> Result<Vec<Listen::ProjectListen>, Vec<String>> {

	Parse::Fn::Fn(Text, Path, TypeScriptExtractor { Events, File:Path })
}

use crate::{
	SkyChannel::{
		Extract::Listen::TypeScriptExtractor::ListenTypeScriptExtractor as TypeScriptExtractor,
		Project::Listen,
	},
};

use ::DeriveChannel::Channel::Project::Event;

use ::DeriveEditor::Editor::Parse;
