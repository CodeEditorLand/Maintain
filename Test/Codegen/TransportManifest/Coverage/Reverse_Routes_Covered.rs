//! # Test::Codegen::TransportManifest::Coverage::Reverse_Routes_Covered: Every reverse route row is an entry and a method/event of the reverse

/// Every reverse route row is an entry and a method/event of the reverse
/// channel.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Reverse::Fn();

	let Notifications =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Requests = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	assert_eq!(
		Notifications + Requests,
		Rows.len(),
		"every reverse route row is Request or Notification"
	);

	let Channel = Model
		.Channels
		.iter()
		.find(|Each| Each.ID.AsStr() == "Reverse")
		.expect("Reverse channel");

	assert_eq!(Channel.Kind, ChannelKind::Duplex, "reverse channel kind");

	assert_eq!(Channel.Methods.len(), Requests, "reverse methods");

	assert_eq!(Channel.Events.len(), Notifications, "reverse events");

	let Expected:BBTreeSet<String> = Rows
		.iter()
		.map(|Row| format!("Reverse/{}/{}", Row.Key, Row.Kind))
		.collect();

	let Actual:BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| Each.ID.starts_with("Reverse/"))
		.map(|Each| Each.ID.clone())
		.collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "reverse manifest entries")
		.expect("every reverse route row has exactly one manifest entry");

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
