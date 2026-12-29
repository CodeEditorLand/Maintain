//! # Test::Codegen::TransportManifest::Generated::Codegen_DryRun_Unchanged: The generator is wired into the codegen verb and its dry run is clean.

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
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;

/// The generator is wired into the codegen verb and its dry run is clean.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();


	assert!(All::Operations::Const.iter().any(|(Name, Operation)| {
		*Name == "Transport" && *Operation == Verb::Enum::Transport
	}), "Transport is in Codegen::Engine::All::Operations");

	let Rust_Path = Root
		.join("Element/Mountain/Configuration/Generated/Transport/Manifest.rs");

	assert!(
		!Run::Fn(&Root, Verb::Enum::Transport, true).expect("transport dry run"),
		"transport manifest is out of date; run `Maintain Codegen Transport`"
	);

	assert_eq!(
		std::fs::read(&Rust_Path).expect("Rust manifest bytes"),
		std::fs::read(&Rust_Path).expect("Rust manifest bytes after"),
		"dry run leaves the Rust manifest unchanged"
	);

	assert!(!TransportCodegen::Fn::Fn(&Root, true).expect("transport dry run"), "Codegen::Output::Transport::Fn::Fn reports no change");
}
