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

	assert_eq!(
		Catalog.Channels.len(),
		Model.Channels.len(),
		"catalog channels"
	);

	assert!(Catalog.Channel("Reverse").is_some(), "reverse channel");

	let mut IDs:BBTreeSet<&str> = BBTreeSet::new();

	for Each in &Model.Entries {
		assert!(IDs.insert(Each.ID.as_str()), "duplicate entry id {}", Each.ID);
	}

	let mut Channel_IDs:BBTreeSet<&str> = BBTreeSet::new();

	for Each in &Model.Channels {
		assert!(
			Channel_IDs.insert(Each.ID.AsStr()),
			"duplicate channel id {}",
			Each.ID
		);
	}

	let mut Classified:BBTreeSet<String> = BBTreeSet::new();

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
	path::{Path, PathBuf},
	sync::OnceLock,
};

use bbtree::unsync::BBTreeSet;
use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::{All, Run, Verb};
use ::CodegenTransport::Output::Transport as TransportCodegen;
use ::Derive::{Relay};
use ::DeriveTransport::{Transport, Transport::{Extract, Policy, Project}};
