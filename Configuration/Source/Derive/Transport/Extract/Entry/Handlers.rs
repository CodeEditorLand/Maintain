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

use crate::{
	Derive::Transport::Extract::{
		Path::HandlerRegistry::Const as HandlerRegistryPath,
		Record::{Handler::Struct as Handler, Registry::Struct as Registry},
		Source::Read::Fn as Read,
	},
	Runtime::Error::{Enum, Result::Type},
};
