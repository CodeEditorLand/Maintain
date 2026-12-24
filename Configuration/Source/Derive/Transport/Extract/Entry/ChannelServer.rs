//! # Derive::Transport::Extract::Entry::ChannelServer: Read the Mountain ChannelServer `CHANNELS` pairs.
//!
//! ## Contract
//!
//! - `Fn`: read the Mountain ChannelServer `Const` pairs.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the Mountain ChannelServer `Const` pairs.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or the
/// `Const` table is missing.
pub fn Fn(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	let Text = Read(LandRoot, ChannelServerPath)?;

	Pairs(&Text, ChannelServerPath, "Const").map_err(Enum::Manifest)
}

use std::path::Path;

use crate::Derive::Transport::Extract::Path::ChannelServer::Const as ChannelServerPath;
use crate::Derive::Transport::Extract::Source::Pairs::Fn as Pairs;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Runtime::Error::{Enum, Result::Type};
