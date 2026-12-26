//! # Test::Codegen::TransportManifest::Support::Handlers: The 287 HandlerRegistry rows.

/// The 287 HandlerRegistry rows.
pub(crate) fn Fn() -> Vec<Extract::Record::Handler::Struct> {

	Extract::Entry::Handlers::Fn(&crate::Support::Root::Fn())
		.expect("handler rows")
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
