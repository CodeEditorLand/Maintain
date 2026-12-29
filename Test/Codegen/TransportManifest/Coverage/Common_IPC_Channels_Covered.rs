//! # Test::Codegen::TransportManifest::Coverage::Common_IPC_Channels_Covered: Every Common IPC channel wire is an entry and a channel method.

/// Every Common IPC channel wire is an entry and a channel method.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Wires = IPCChannel::Enum::All();

	assert_eq!(
		Wires.len(),
		Policy::Pin::ChannelCount::Const,
		"IPC channel wires"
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

	assert_eq!(Wires.len(), 588, "588 Common IPC wires covered");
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
