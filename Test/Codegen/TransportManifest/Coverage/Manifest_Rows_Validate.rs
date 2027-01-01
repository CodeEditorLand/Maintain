//! # Test::Codegen::TransportManifest::Coverage::Manifest_Rows_Validate: Every generated manifest row validates and every id is unique.

/// Every generated manifest row validates and every id is unique.
#[test]
fn Manifest_Rows_Validate() {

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
		assert!(
			!Each.NoticeID.is_empty(),

			"entry row NoticeID is non-empty"
		);

		assert!(
			IDs.insert(Each.NoticeID.as_str()),

			"duplicate entry id {}",

			Each.NoticeID
		);
	}

	let mut Channel_IDs:BBTreeSet<&str> = BBTreeSet::new();

	for Each in &Model.Channels {
		assert!(
			!Each.NoticeID.is_empty(),

			"channel row NoticeID is non-empty"
		);

		assert!(
			Channel_IDs.insert(Each.NoticeID.as_str()),

			"duplicate channel id {}",

			Each.NoticeID
		);
	}

	let mut Classified:BBTreeSet<String> = BBTreeSet::new();

	let mut Classified_IDs:BBTreeSet<String> = BBTreeSet::new();

	for Each in &Model.Classified {
		assert!(!Each.NoticeID.is_empty(), "classification NoticeID is non-empty");

		assert!(
			Classified_IDs.insert(Each.NoticeID.clone()),

			"duplicate classification id {}",

			Each.NoticeID
		);

		assert!(
			Classified.insert(format!(
				"{}|{}|{}",

				Each.Body.Source, Each.Body.ID, Each.Body.Reason
			)),

			"duplicate classification {} {}",

			Each.Body.Source,

			Each.Body.ID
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
