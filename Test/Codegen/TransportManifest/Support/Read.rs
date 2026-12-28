//! # Test::Codegen::TransportManifest::Support::Read: Read one file, failing loudly when it is absent.

/// Read one file, failing loudly when it is absent.
pub(crate) fn Fn(Path:&Path) -> String {

	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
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
