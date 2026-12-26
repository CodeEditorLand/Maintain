//! # Test::Codegen::TransportManifest::Support::Reverse: The 688 reverse rows.

/// The 688 reverse rows.
pub(crate) fn Fn() -> Vec<Extract::Record::Reverse::Struct> {

	Extract::Entry::Reverse::Fn(&crate::Support::Root::Fn())
		.expect("reverse rows")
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
