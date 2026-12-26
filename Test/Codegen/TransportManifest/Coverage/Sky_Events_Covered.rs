//! # Test::Codegen::TransportManifest::Coverage::Sky_Events_Covered: Every Common Sky event wire is an Event entry.

/// Every Common Sky event wire is an Event entry.
#[test]
fn Fn() {

	let Model = crate::Support::Model::Fn();

	let Events = IPCSkyEvent::Enum::All();

	assert_eq!(
		Events.len(),

		Policy::Pin::SkyEventCount::Const,

		"Sky event wires"
	);

	for Variant in Events {
		let Wire = Variant.AsStr();

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == format!("SkyEvent/{Wire}"))
			.unwrap_or_else(|| panic!("no SkyEvent entry for {Wire}"));

		assert_eq!(Entry.Kind, Kind::Event, "{Wire} kind");

		assert_eq!(Entry.Handler.Function, Variant.Name(), "{Wire} variant");
	}

	assert_eq!(Events.len(), 182, "182 Sky events covered");
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};

use LibraryMaintain::{
	Build::Contract::Fact,
	Codegen::{
		Engine::{All, Run, Verb},
		Output::Transport as TransportCodegen,
	},
	Derive::{
		Relay,
		Transport,
		Transport::{Extract, Policy, Project},
	},
};
