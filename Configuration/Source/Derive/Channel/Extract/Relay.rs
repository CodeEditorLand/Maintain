//! # Derive::Channel::Extract::Relay: Read every relay pair in a TypeScript module.
//!
//! ## Contract
//!
//! - `Fn`: Read every relay pair in a TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract`; the parent module owns the shared
//!   contract.

use crate::Derive::Channel::Extract::Relay::RelayExtractor::Struct as RelayExtractor_Row;
use crate::Derive::Channel::Project::{Event, Relay};

/// Read every relay pair in a TypeScript module.
///
/// A relay is a top-level two-element array: a channel (either a string
/// literal or a `SkyEvent.<Variant>` member resolved through `Events`) and a
/// call whose first argument is a string literal. Only that shape is read;
/// anything else is left out rather than guessed.
///
/// # Errors
///
/// Returns `Err` when the module fails to parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Relay::Struct>, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(Text, Path, RelayExtractor_Row { Events })
}

#[path = "Relay/Channel.rs"]
pub mod Channel;

#[path = "Relay/Collect.rs"]
pub mod Collect;

#[path = "Relay/RelayExtractor.rs"]
pub mod RelayExtractor;
