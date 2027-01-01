//! # DeriveChannel::Channel::Extract::Relay: Read every relay pair in a TypeScript module.
//!
//! ## Contract
//!
//! - `Fn`: Read every relay pair in a TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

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
	Text: &str,

	Path: &str,

	Events: &[Event::ProjectEventRow],
) -> Result<Vec<Relay::ProjectRelay>, Vec<String>> {
	::DeriveEditor::Editor::Parse::Fn::Fn(
		Text,
		Path,
		RelayExtractor_Row { Events },
	)
}

#[path = "Relay/Channel.rs"]
pub mod Channel;

#[path = "Relay/Collect.rs"]
pub mod Collect;

#[path = "Relay/RelayExtractor.rs"]
pub mod RelayExtractor;

use crate::Channel::{
	Extract::Relay::RelayExtractor::RelayRelayExtractor as RelayExtractor_Row,
	Project::{Event, Relay},
};
