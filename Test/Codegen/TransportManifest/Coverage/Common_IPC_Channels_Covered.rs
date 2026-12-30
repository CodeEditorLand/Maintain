//! # Test::Codegen::TransportManifest::Coverage::Common_IPC_Channels_Covered: Every Common IPC channel wire is an entry and a channel method.

/// Every Common IPC channel wire is an entry and a channel method.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Wires = IPCChannel::Enum::All();

	let Measured = crate::Support::Measurement::Fn();

	assert_eq!(
		Wires.len(),
		Measured.ByFamily.get("IPC").copied().unwrap_or(0),
		"SurfaceDescriptor IPC family count equals the Common IPC wires"
	);

	for Variant in Wires {
		let Wire = Variant.AsStr();

		let (Prefix, Method) = match Wire.split_once(':') {
			Some((Head, Tail)) => (Head, Tail),

			None => (Wire, Wire),
		};

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == format!("IPC/{Wire}"))
			.unwrap_or_else(|| panic!("no IPC entry for {Wire}"));

		assert_eq!(Entry.Kind, Kind::ChannelCall, "{Wire} kind");

		assert_eq!(Entry.Priority, Variant.Priority(), "{Wire} priority");

		assert_eq!(
			Entry.ChannelID.as_ref().map(|Each| Each.AsStr().to_string()),
			Some(format!("IPC/{Prefix}")),
			"{Wire} channel id"
		);

		assert!(
			Model
				.Channels
				.iter()
				.find(|Each| Each.ID.AsStr() == format!("IPC/{Prefix}"))
				.unwrap_or_else(|| panic!("no IPC channel for {Prefix}"))
				.Methods
				.iter()
				.any(|Each| Each == Method),
			"{Wire} method {Method} missing from IPC/{Prefix}"
		);
	}

	let Expected:BBTreeSet<String> = Wires
		.iter()
		.map(|Variant| format!("IPC/{}", Variant.AsStr()))
		.collect();

	let Actual:BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| Each.ID.starts_with("IPC/"))
		.map(|Each| Each.ID.clone())
		.collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "IPC manifest entries")
		.expect("every Common IPC wire has exactly one manifest entry");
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
