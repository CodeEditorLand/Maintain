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
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::{All, Run, Verb};
use ::Codegen::Output::Transport as TransportCodegen;
use Derive::{
	Relay,
	Transport,
	Transport::{Extract, Policy, Project},
};
