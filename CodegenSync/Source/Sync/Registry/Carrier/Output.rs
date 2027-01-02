//! # CodegenSync::Sync::Registry::Carrier::Output: the twelve rendered carrier artefacts
//!
//! ## Contract
//!
//! - `CarrierOutputRow`: one rendered `Artefact::SyncArtefact` for each of the
//!   twelve carrier destinations; `Empty()` builds the all-blank row for a run
//!   whose probes all hit.
//!
//! ## Limits
//!
//! - Holds rendered text only; the caller owns the dry-run and write decision.

/// The twelve rendered carrier artefacts.
#[derive(Debug, Clone)]
pub struct CarrierOutputRow {
	/// The `Channel.rs` carrier.
	pub Channel: Artefact::SyncArtefact,

	/// The `SkyEvent.rs` carrier.
	pub SkyEvent: Artefact::SyncArtefact,

	/// The `Priority.rs` carrier.
	pub Priority: Artefact::SyncArtefact,

	/// The `Route/Alias.rs` carrier.
	pub Alias: Artefact::SyncArtefact,

	/// The `Route/Predicate.rs` carrier.
	pub Predicate: Artefact::SyncArtefact,

	/// The `Route/Tier.rs` carrier.
	pub Tier: Artefact::SyncArtefact,

	/// The `Route/Swallow.rs` carrier.
	pub Swallow: Artefact::SyncArtefact,

	/// The `Route/StockChannel.rs` carrier.
	pub StockChannel: Artefact::SyncArtefact,

	/// The `Route/DisabledWire.rs` carrier.
	pub DisabledWire: Artefact::SyncArtefact,

	/// The `Route/Pinned.rs` carrier.
	pub Pinned: Artefact::SyncArtefact,

	/// The `CommandDescriptor/FileRows.rs` carrier.
	pub FileRows: Artefact::SyncArtefact,

	/// The `CommandDescriptor/DomainRows.rs` carrier.
	pub DomainRows: Artefact::SyncArtefact,
}

impl CarrierOutputRow {
	/// Build the all-blank row used when every carrier probe hit.
	pub fn Empty() -> Self {
		let Blank = || Artefact::SyncArtefact {
			Path: PathBuf::new(),

			Text: String::new(),
		};

		Self {
			Channel: Blank(),
			SkyEvent: Blank(),
			Priority: Blank(),
			Alias: Blank(),
			Predicate: Blank(),
			Tier: Blank(),
			Swallow: Blank(),
			StockChannel: Blank(),
			DisabledWire: Blank(),
			Pinned: Blank(),
			FileRows: Blank(),
			DomainRows: Blank(),
		}
	}
}

use std::path::PathBuf;

use crate::Sync::Artefact;
