//! # DeriveSkyChannel::SkyChannel::RequestEmits: read `SendUserInterfaceRequest` call sites in one Rust module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Emit::ProjectEmit>, String>`: read `SendUserInterfaceRequest`
//!   call sites in one Rust module whose second argument resolves to a `sky://`
//!   wire.
//! - `MUST` ignore a module whose leading doc header carries `//! ## Legacy`.
//! - Refuses a source that does not parse with a `Path`-prefixed message.

/// Read `SendUserInterfaceRequest` call sites in one Rust module whose second
/// argument resolves to a `sky://` wire.
///
/// # Errors
///
/// Returns a `Path`-prefixed message when `Text` does not parse.
pub fn Fn(
	Text: &str,

	Path: &str,

	Events: &[Event::ProjectEventRow],
) -> Result<Vec<Emit::ProjectEmit>, String> {
	if crate::SkyChannel::Extract::Emit::Legacy::Fn(Text) {
		return Ok(Vec::new());
	}

	let Source =
		syn::parse_file(Text).map_err(|Each| format!("{Path}: {Each}"))?;

	let mut Collector = RequestCollector {
		File: Path.to_string(),

		Found: Vec::new(),

		Events,

		Scopes: Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

use ::DeriveChannel::Channel::Project::Event;

use crate::SkyChannel::Project::Emit;
use super::RequestCollector::Struct::SkyChannelRequestCollector as RequestCollector;
