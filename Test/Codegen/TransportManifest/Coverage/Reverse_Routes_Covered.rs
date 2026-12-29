//! # Test::Codegen::TransportManifest::Coverage::Reverse_Routes_Covered: Every reverse route row is an entry and a method/event of the reverse

/// Every reverse route row is an entry and a method/event of the reverse
/// channel.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Reverse::Fn();

	assert_eq!(Rows.len(), Policy::Pin::ReverseRowCount::Const, "reverse rows");

	let Keys:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Notification").count(),
		347,
		"reverse notifications"
	);

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Request").count(),
		341,
		"reverse requests"
	);

	assert_eq!(Keys.len(), 684, "reverse distinct keys");

	let Channel = Model
		.Channels
		.iter()
		.find(|Each| Each.ID.AsStr() == "Reverse")
		.expect("Reverse channel");

	assert_eq!(Channel.Kind, ChannelKind::Duplex, "reverse channel kind");

	assert_eq!(Channel.Methods.len(), 341, "reverse methods");

	assert_eq!(Channel.Events.len(), 347, "reverse events");

	for Row in &Rows {
		let ID = format!("Reverse/{}/{}", Row.Key, Row.Kind);

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("no reverse entry for {ID}"));

		match Row.Kind.as_str() {
			"Request" => {
				assert_eq!(Entry.Kind, Kind::ChannelCall, "{ID} kind");

				assert!(
					Channel.Methods.contains(&Row.Key),
					"{ID} not a reverse method"
				);
			},

			"Notification" => {
				assert_eq!(Entry.Kind, Kind::ChannelEvent, "{ID} kind");

				assert!(
					Channel.Events.contains(&Row.Key),
					"{ID} not a reverse event"
				);
			},

			Other => panic!("{ID} has unknown kind {Other}"),
		}

		assert!(Entry.Proxy.is_some(), "{ID} proxy ref");

		assert_eq!(Entry.Shape.Source, ShapeSource::Rest, "{ID} shape source");

		assert!(!Entry.Shape.Name.is_empty(), "{ID} shape name");

		assert_eq!(
			Entry.ChannelID.as_ref().map(|Each| Each.AsStr()),
			Some("Reverse"),
			"{ID} channel id"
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
