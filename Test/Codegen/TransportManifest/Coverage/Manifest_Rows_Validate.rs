//! # Test::Codegen::TransportManifest::Coverage::Manifest_Rows_Validate: Every generated manifest row validates and every id is unique.

/// Every generated manifest row validates and every id is unique.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	Validate::Manifest(&Model.Entries, &Model.Channels)
		.expect("derived manifest validates");

	let Catalog =
		Lookup::Catalog::New(Model.Entries.clone(), Model.Channels.clone())
			.expect("catalog builds");

	assert_eq!(Catalog.Entries.len(), Model.Entries.len(), "catalog entries");

	assert_eq!(Catalog.Channels.len(), Model.Channels.len(), "catalog channels");

	assert!(Catalog.Channel("Reverse").is_some(), "reverse channel");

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
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use ::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use Derive::Transport;
use Derive::Transport::Extract;
use Derive::Transport::Policy;
use Derive::Transport::Project;