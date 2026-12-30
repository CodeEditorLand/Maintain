//! # Test::Knowledge::Sync::Tables::Tables: Read the pinned Common channel table and route metadata.

/// Read the pinned Common channel table and route metadata.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Channel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),
	)
	.expect("the channel table is readable");

	let Events = Extract::Fn::Fn(&Channel, "Channel.rs", "DefineChannels")
		.expect("the channel table is extracted");

	assert!(
		Events.len() > 100,
		"the channel table carries the whole registry, not a fragment"
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "CommandsExecute" && Each.Wire == "commands:execute"
		}),
		"the command channel is derived from its variant"
	);

	let (Aliases, Predicates, Tiers, Swallows) = RouteTable::Fn::Fn(
		&Root.join("../.."),
		&Channel,
		"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	)
	.expect("the route metadata is extracted");

	assert!(
		Aliases.iter().any(|Each| {
			Each.Channel == "localFilesystem" && Each.Prefix == "file"
		}),
		"the filesystem alias is derived from the Route module"
	);

	assert!(
		Predicates.iter().any(|Each| Each.Prefix == "extensionHostStarter"),
		"the extension-host prefix is derived from the Route module"
	);

	assert!(
		Tiers.iter().any(|Each| {
			Each.Prefix == "file" && Each.Capability == "FileSystem"
		}),
		"the file tier capability is derived from the Route module"
	);

	assert!(
		Swallows.iter().any(|Each| {
			Each.Channel == "statusbar:set"
				&& Each.Kind == "Native"
				&& Each.Owner == "Wind"
		}),
		"the status bar swallow row is derived from the Route module"
	);

	assert!(
		Define::Extract::Fn::Fn(
			&std::fs::read_to_string(Root.join(
				"../Common/Configuration/Source/Runtime/Build/Define/Table.rs"
			),)
			.expect("the define table is readable"),
			"Define/Table.rs"
		)
		.expect("the define table is extracted")
		.iter()
		.any(|Each| {
			Each.Define == "__DEV__"
				&& Each.Env == "NODE_ENV"
				&& Each.Default == "production"
				&& Each.Kind == "Dev"
		}),
		"the dev define row is derived from the Table constant"
	);

	assert!(
		Stub::Extract::Fn::Fn(
			&std::fs::read_to_string(Root.join(
				"../Common/Configuration/Source/Workbench/IPC/ChannelStub/Table.rs"
			),)
			.expect("the stub table is readable"),
			"ChannelStub/Table.rs"
		)
		.expect("an empty stub table is extracted, not refused")
		.is_empty(),
		"the stub table is burned down to no rows"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
