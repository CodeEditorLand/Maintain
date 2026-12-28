//! # Test::Codegen::TransportManifest::Support::ChannelServer: The 76 ChannelServer pairs.

/// The 76 ChannelServer pairs.
pub(crate) fn Fn() -> Vec<(String, String)> {

	Extract::Entry::ChannelServer::Fn(&crate::Support::Root::Fn())
		.expect("channel server pairs")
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

use LibraryMaintain::{
	Build::Contract::Fact,
	Codegen::{
		Engine::{All, Run, Verb},
		Output::Transport as TransportCodegen,
	},
	Derive::{
		Relay,
		Transport,
		Transport::{Extract, Policy, Project},
	},
};
