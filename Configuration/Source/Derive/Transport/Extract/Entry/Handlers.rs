//! # Derive::Transport::Extract::Entry::Handlers: Read the HandlerRegistry rows.
//!
//! ## Contract
//!
//! - `Fn`: read the HandlerRegistry rows.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the HandlerRegistry rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the registry is unreadable or malformed.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Handler>> {
	let Text = Read(LandRoot, HandlerRegistryPath)?;

	let Document:Registry = serde_json::from_str(&Text).map_err(|Why| {
		Enum::Manifest(format!("transport: {HandlerRegistryPath}: {Why}"))
	})?;

	Ok(Document.Handlers)
}

use std::path::Path;

use crate::Derive::Transport::Extract::Path::HandlerRegistry::Const as HandlerRegistryPath;
use crate::Derive::Transport::Extract::Record::Handler::Struct as Handler;
use crate::Derive::Transport::Extract::Record::Registry::Struct as Registry;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Runtime::Error::{Enum, Result::Type};
