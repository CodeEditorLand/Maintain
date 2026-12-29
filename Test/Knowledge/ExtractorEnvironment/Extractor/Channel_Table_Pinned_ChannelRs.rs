//! # Test::Knowledge::ExtractorEnvironment::Extractor::Channel_Table_Pinned_ChannelRs: The pinned channel registry yields its wires and route metadata.

/// The pinned channel registry yields its wires and route metadata.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	);

	let Events = ChannelExtract::Fn::Fn(&Text, "Channel.rs", "DefineChannels")
		.expect("the table is extracted");

	assert!(
		Events.len() > 300,
		"the whole registry is read (got {})",
		Events.len()
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "CommandsExecute" && Each.Wire == "commands:execute"
		}),
		"the command channel is read"
	);

	let (Aliases, Predicates, Tiers, _) = ChannelExtract::RouteTable::Fn::Fn(
		&crate::Support::LandRoot::Fn(),
		&Text,
		"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	)
	.expect("the route metadata is extracted");

	assert!(
		Aliases.iter().any(|Each| {
			Each.Channel == "localFilesystem" && Each.Prefix == "file"
		}),
		"the filesystem alias is read"
	);

	assert!(
		Predicates.iter().any(|Each| Each.Prefix == "extensionHostStarter"),
		"the extension-host predicate is read"
	);

	assert!(
		Tiers.iter().any(|Each| {
			Each.Prefix == "file" && Each.Capability == "FileSystem"
		}),
		"the file tier capability is read"
	);
}

use std::path::PathBuf;
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use LibraryMaintain::Derive::Runtime::Extract as RuntimeExtract;
use LibraryMaintain::Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use LibraryMaintain::Derive::Track::Extract as TrackExtract;
use LibraryMaintain::Derive::Track::Project::Predicate;
