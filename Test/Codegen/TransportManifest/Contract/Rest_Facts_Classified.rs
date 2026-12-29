//! # Test::Codegen::TransportManifest::Contract::Rest_Facts_Classified: Rest fact rows are each covered or classified exactly once.

/// Rest fact rows are each covered or classified exactly once.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Knowledge = crate::Support::Root::Fn().join("Target/Knowledge.redb");

	let Channels = Fact::Read::Fn::<Store::Contract::Channel::Type>(
		&Knowledge,
		"channels",
		Store::Contract::Channel::Read,
	)
	.expect("channel facts");

	let Pairs = crate::Support::ChannelServer::Fn();

	let Vanilla:BTreeSet<&str> =
		Pairs.iter().map(|(Name, _)| Name.as_str()).collect();

	let mut Channel_Covered = 0usize;

	let mut Channel_Classified = 0usize;

	for Row in &Channels {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Source == "RestChannel" && Each.ID == ID);

		if Vanilla.contains(Row.ID.as_str()) {
			assert!(!Classified, "aliased channel {ID} is classified");

			Channel_Covered += 1;
		} else {
			assert!(Classified, "unaliased channel {ID} is not classified");

			Channel_Classified += 1;
		}
	}

	assert_eq!(Channels.len(), 99, "Rest channel rows");

	assert_eq!(Channel_Covered, 60, "Rest channel aliases");

	assert_eq!(Channel_Classified, 39, "classified Rest channels");

	let Proxies = Fact::Read::Fn::<Store::Contract::Proxy::Type>(
		&Knowledge,
		"proxies",
		Store::Contract::Proxy::Read,
	)
	.expect("proxy facts");

	let Reverse = crate::Support::Reverse::Fn();

	let Reverse_Shapes:BTreeSet<&str> =
		Reverse.iter().map(|Each| Each.Shape.as_str()).collect();

	let mut Proxy_Covered = 0usize;

	let mut Proxy_Classified = 0usize;

	for Row in &Proxies {
		let ID = format!("{}@{}", Row.ID, Row.Module);

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Source == "Proxy" && Each.ID == ID);

		if Reverse_Shapes.contains(Row.ID.as_str()) {
			assert!(!Classified, "referenced proxy {ID} is classified");

			Proxy_Covered += 1;
		} else {
			assert!(Classified, "unreferenced proxy {ID} is not classified");

			Proxy_Classified += 1;
		}
	}

	assert_eq!(Proxies.len(), 170, "Rest proxy rows");

	assert_eq!(Proxy_Covered, 62, "reverse-referenced proxies");

	assert_eq!(Proxy_Classified, 108, "classified proxies");

	let Surfaces = Fact::Read::Fn::<Store::Inventory::Surface::Type>(
		&Knowledge,
		"surfaces",
		Store::Inventory::Surface::Read,
	)
	.expect("surface facts");

	assert_eq!(Surfaces.len(), 136, "Rest surface rows");

	for Row in &Surfaces {
		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "Surface" && Each.ID == Row.ID),
			"surface {} is not classified",
			Row.ID
		);
	}

	let Commands = Fact::Read::Fn::<Store::Contract::Command::Type>(
		&Knowledge,
		"commands",
		Store::Contract::Command::Read,
	)
	.expect("command facts");

	assert_eq!(Commands.len(), 196, "Rest command rows");

	for Row in &Commands {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "Command" && Each.ID == ID),
			"command {ID} is not classified"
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
