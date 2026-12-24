//! # Codegen::Sync::Registry::SkyChannel::RequestEmits: read `SendUserInterfaceRequest` call sites in one Rust module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str, Events:&[Event::Struct]) -> Result<Vec<Emit::Struct>, String>`:
//!   read `SendUserInterfaceRequest` call sites in one Rust module whose
//!   second argument resolves to a `sky://` wire.
//! - `MUST` ignore a module whose leading doc header carries `//! ## Legacy`.
//! - Refuses a source that does not parse with a `Path`-prefixed message.

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Project::Emit;

use super::RequestCollector::Struct::Struct as RequestCollector;

/// Read `SendUserInterfaceRequest` call sites in one Rust module whose second
/// argument resolves to a `sky://` wire.
///
/// # Errors
///
/// Returns a `Path`-prefixed message when `Text` does not parse.
pub fn Fn(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Emit::Struct>, String> {
	if crate::Derive::SkyChannel::Extract::Emit::Legacy::Fn(Text) {
		return Ok(Vec::new());
	}

	let Source =
		syn::parse_file(Text).map_err(|Each| format!("{Path}: {Each}"))?;

	let mut Collector = RequestCollector {
		File:Path.to_string(),

		Found:Vec::new(),

		Events,

		Scopes:Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}
