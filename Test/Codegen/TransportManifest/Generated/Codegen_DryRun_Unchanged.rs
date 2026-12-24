//! # Test::Codegen::TransportManifest::Generated::Codegen_DryRun_Unchanged: The generator is wired into the codegen verb and its dry run is clean.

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

/// The generator is wired into the codegen verb and its dry run is clean.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();

	let Wired = All::Operations::Const.iter().any(|(Name, Operation)| {
		*Name == "Transport" && *Operation == Verb::Enum::Transport
	});

	assert!(Wired, "Transport is in Codegen::Engine::All::Operations");

	let Rust_Path = Root
		.join("Element/Mountain/Configuration/Generated/Transport/Manifest.rs");

	let Ts_Path =
		Root.join("Element/Wind/Source/Transport/Generated/Manifest.ts");

	let Rust_Before = std::fs::read(&Rust_Path).expect("Rust manifest bytes");

	let Ts_Before = std::fs::read(&Ts_Path).expect("TS manifest bytes");

	let Changed =
		Run::Fn(&Root, Verb::Enum::Transport, true).expect("transport dry run");

	assert!(
		!Changed,
		"transport manifest is out of date; run `Maintain Codegen Transport`"
	);

	assert_eq!(
		Rust_Before,
		std::fs::read(&Rust_Path).expect("Rust manifest bytes after"),
		"dry run leaves the Rust manifest unchanged"
	);

	assert_eq!(
		Ts_Before,
		std::fs::read(&Ts_Path).expect("TS manifest bytes after"),
		"dry run leaves the TS manifest unchanged"
	);

	let Changed = TransportCodegen::Fn::Fn(&Root, true).expect("transport dry run");

	assert!(!Changed, "Codegen::Output::Transport::Fn::Fn reports no change");
}
