//! # Test::Codegen::TransportManifest::Support::Model: The derived model, once per test.

/// The derived model, once per test.
pub(crate) fn Fn() -> Project::Model::Struct {

	static MODEL:OnceLock<Project::Model::Struct> = OnceLock::new();

	MODEL
		.get_or_init(|| {
			Transport::Fn::Fn(&crate::Support::Root::Fn())
				.expect("transport manifest derives")
		})
		.clone()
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
