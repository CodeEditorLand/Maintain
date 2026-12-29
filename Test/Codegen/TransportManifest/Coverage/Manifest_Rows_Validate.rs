//! # Test::Codegen::TransportManifest::Coverage::Manifest_Rows_Validate: Every generated manifest row validates and every id is unique.

/// Every generated manifest row validates and every id is unique.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	Validate::Manifest(&Model.Entries, &Model.Channels)
		.expect("derived manifest validates");

	assert_eq!(Model.Entries.len(), 2144, "manifest entries");

	assert_eq!(Model.Channels.len(), 266, "manifest channels");

	assert_eq!(Model.Classified.len(), 3425, "classified source rows");

	let Catalog =
		Lookup::Catalog::New(Model.Entries.clone(), Model.Channels.clone())
			.expect("catalog builds");

	assert_eq!(Catalog.Entries.len(), 2144, "catalog entries");

	assert_eq!(Catalog.Channels.len(), 266, "catalog channels");

	assert!(Catalog.Channel("Reverse").is_some(), "reverse channel");

	let Kinds:BTreeMap<&str, usize> =
		Model.Entries.iter().fold(BTreeMap::new(), |mut Map, Each| {
			*Map.entry(match Each.Kind {
				Kind::Request => "Request",

				Kind::Notification => "Notification",

				Kind::Event => "Event",

				Kind::ChannelCall => "ChannelCall",

				Kind::ChannelEvent => "ChannelEvent",
			})
			.or_default() += 1;

			Map
		});

	assert_eq!(Kinds.get("ChannelCall"), Some(&1492), "ChannelCall entries");

	assert_eq!(Kinds.get("ChannelEvent"), Some(&347), "ChannelEvent entries");

	assert_eq!(Kinds.get("Event"), Some(&192), "Event entries");

	assert_eq!(Kinds.get("Request"), Some(&114), "Request entries");

	assert_eq!(
		Model
			.Channels
			.iter()
			.filter(|Each| Each.Kind == ChannelKind::Call)
			.count(),
		265,
		"call channels"
	);

	assert_eq!(
		Model
			.Channels
			.iter()
			.filter(|Each| Each.Kind == ChannelKind::Duplex)
			.count(),
		1,
		"duplex channel"
	);

	let mut IDs:BTreeSet<&str> = BTreeSet::new();

	for Each in &Model.Entries {
		assert!(IDs.insert(Each.ID.as_str()), "duplicate entry id {}", Each.ID);
	}

	let mut Channel_IDs:BTreeSet<&str> = BTreeSet::new();

	for Each in &Model.Channels {
		assert!(
			Channel_IDs.insert(Each.ID.AsStr()),
			"duplicate channel id {}",
			Each.ID
		);
	}

	let mut Classified:BTreeSet<String> = BTreeSet::new();

	for Each in &Model.Classified {
		assert!(
			Classified
				.insert(format!("{}|{}|{}", Each.Source, Each.ID, Each.Reason)),
			"duplicate classification {} {}",
			Each.Source,
			Each.ID
		);
	}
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
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;
