//! # CodegenSync::Sync::Registry::Channel::Output: the rendered channel barrel, compact constants and row table
//!
//! ## Contract
//!
//! - `ChannelOutputRow`: the three rendered channel artefacts before the write
//!   decision: `Main` (the `Channel.ts` barrel), `Compact` (the startup
//!   constants module) and `Table` (the full row table).

/// The three rendered channel artefacts before the write decision.
pub struct ChannelOutputRow {
	/// The `Channel.ts` barrel re-exporting the compact module and the default
	/// table.
	pub Main: Artefact::SyncArtefact,

	/// The compact `Channel.Constants.ts` startup projection.
	pub Compact: Artefact::SyncArtefact,

	/// The lazy `Channel.Table.ts` full row table.
	pub Table: Artefact::SyncArtefact,
}

use crate::Sync::Artefact;
