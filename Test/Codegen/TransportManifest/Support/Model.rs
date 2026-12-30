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
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::{All, Run, Verb};
use ::Codegen::Output::Transport as TransportCodegen;
use Derive::{
	Relay,
	Transport,
	Transport::{Extract, Policy, Project},
};
