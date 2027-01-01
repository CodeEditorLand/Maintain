//! # DeriveTransport::Transport::Extract::Entry::ChannelServer: Read the Mountain ChannelServer `CHANNELS` pairs.
//!
//! ## Contract
//!
//! - `Fn`: read the Mountain ChannelServer `Const` pairs.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Entry`; the parent
//!   module owns the shared contract.

/// Read the Mountain ChannelServer `Const` pairs.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or the
/// `Const` table is missing.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Vec<(String, String)>> {
	let Text = Read(LandRoot, ChannelServerPath)?;

	Pairs(&Text, ChannelServerPath, "Const").map_err(RuntimeErrorEnum::Manifest)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Transport::Extract::{
	Path::ChannelServer::Const as ChannelServerPath,
	Source::{Pairs::Fn as Pairs, Read::Fn as Read},
};
