//! # Test::Codegen::TransportManifest::Coverage::Sky_Events_Covered: Every Common Sky event wire is an Event entry.

/// Every Common Sky event wire is an Event entry.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Events = IPCSkyEvent::Enum::All();

	let Measured = crate::Support::Measurement::Fn();

	assert_eq!(
		Events.len(),
		Measured.ByFamily.get("SkyEvent").copied().unwrap_or(0),
		"SurfaceDescriptor SkyEvent family count equals the Common Sky events"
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

	let Expected:BBTreeSet<String> = Events
		.iter()
		.map(|Variant| format!("SkyEvent/{}", Variant.AsStr()))
		.collect();

	let Actual:BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| Each.ID.starts_with("SkyEvent/"))
		.map(|Each| Each.ID.clone())
		.collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "SkyEvent manifest entries")
		.expect("every Common Sky event wire has exactly one manifest entry");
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
