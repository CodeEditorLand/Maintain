//! # Test::Codegen::TransportManifest::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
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
