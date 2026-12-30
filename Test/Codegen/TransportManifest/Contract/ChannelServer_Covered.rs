//! # Test::Codegen::TransportManifest::Contract::ChannelServer_Covered: Every ChannelServer pair aliases an IPC channel or is classified.

/// Every ChannelServer pair aliases an IPC channel or is classified.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Pairs = crate::Support::ChannelServer::Fn();

	assert_eq!(
		Pairs.len(),
		Policy::Pin::ChannelServerCount::Const,
		"ChannelServer rows"
	);

	let Classified:BBTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Source == "ChannelServer")
		.map(|Each| Each.ID.as_str())
		.collect();

	let mut Aliased = 0usize;

	let mut Missing = 0usize;

	for (Name, Prefix) in &Pairs {
		match Model
			.Channels
			.iter()
			.find(|Each| Each.ID.AsStr() == format!("IPC/{Prefix}"))
		{
			Some(_) => Aliased += 1,

			None => {
				assert!(
					Classified.contains(Name.as_str()),
					"ChannelServer {Name} -> {Prefix} is neither aliased nor classified"
				);

				Missing += 1;
			},
		}
	}

	assert_eq!(Aliased + Missing, 76, "76 ChannelServer pairs covered");

	assert_eq!(Aliased, 71, "71 ChannelServer aliases");

	assert_eq!(Missing, 5, "5 classified ChannelServer pairs");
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
