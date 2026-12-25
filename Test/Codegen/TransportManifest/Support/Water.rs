//! # Test::Codegen::TransportManifest::Support::Water: The 172/1037/565/3 Water RPC tables.

/// The 172/1037/565/3 Water RPC tables.
pub(crate) fn Fn() -> Extract::Record::WaterRpc::Struct {
	Extract::Entry::WaterRpc::Fn(&crate::Support::Root::Fn())
		.expect("water rpc tables")
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IpcChannel, SkyEvent as IpcSkyEvent},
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
