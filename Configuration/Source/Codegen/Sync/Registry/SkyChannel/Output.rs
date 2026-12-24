//! # Codegen::Sync::Registry::SkyChannel::Output: the rendered mirror and the channel rows the warning pass prints
//!
//! ## Contract
//!
//! - `Struct`: the rendered mirror and the channel rows the warning pass
//!   prints.

/// The rendered mirror and the channel rows the warning pass prints.
pub struct Struct {
	/// The rendered `SkyChannels.ts` artefact.
	pub Plan:Artefact::Struct,

	/// The joined channel rows, in wire-name order.
	pub Channels:Vec<Channel::Struct>,
}

use crate::Codegen::Sync::Artefact;
use crate::Derive::SkyChannel::Project::Channel;
