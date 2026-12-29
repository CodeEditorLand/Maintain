//! # Test::Knowledge::Sync::Helper::Channel_Event_Bridge: The channel-event bridge rows resolve SkyEvent variants to wires and

/// The channel-event bridge rows resolve SkyEvent variants to wires and
/// validate against the channel registry and the Mountain emit set.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let LandRoot =
		Root.parent().and_then(|Each| Each.parent()).expect("land root");

	let Output =
		LibraryMaintain::Codegen::Sync::Registry::SkyChannel::Fn::Fn(LandRoot)
			.expect("the sky channels render");

	let Rows =
		LibraryMaintain::Codegen::Sync::Registry::ChannelEvent::Rows::Fn(
			LandRoot,
			&Output.Channels,
		)
		.expect("the channel-event rows derive");

	let Row = |Channel:&str, Event:&str| {
		Rows.iter()
			.find(|Each| Each.Channel == Channel && Each.Event == Event)
			.unwrap_or_else(|| panic!("missing row {Channel}::{Event}"))
	};

	assert_eq!(
		Row("configuration", "onDidChangeConfiguration").Wire,
		"sky://configuration/changed",
		"configuration event resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("localPty", "onProcessReady").Wire,
		"sky://terminal/create",
		"localPty ready row resolves to the terminal create wire"
	);

	assert_eq!(
		Row("workspaces", "onDidChangeWorkspaceFolders").Wire,
		"sky://workspaces/changed",
		"workspaces event resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("localPty", "onProcessData").Variant,
		"TerminalData",
		"the authored variant binding is carried on the derived row"
	);

	assert_eq!(Rows.len(), 19, "every authored semantic binding resolves");

	assert_eq!(
		Row("extensions", "onDidInstallExtensions").Wire,
		"sky://extensions/installed",
		"plural install event is derived from the generated rows"
	);

	assert_eq!(
		Row("extensions", "onInstallExtension").Wire,
		"sky://extensions/installed",
		"singular install event is derived from the generated rows"
	);

	assert_eq!(
		Row("extensions", "onUninstallExtension").Wire,
		"sky://extensions/uninstalled",
		"singular uninstall event is derived from the generated rows"
	);

	assert_eq!(
		Row("file", "fileChange").Wire,
		"sky://vfs/fileChange",
		"file.fileChange resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("localPty", "onDidChangeProperty").Wire,
		"sky://terminal/property-changed",
		"terminal property change resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("storage", "onDidChangeStorage").Wire,
		"sky://storage/changed",
		"storage change resolves through the SkyEvent table"
	);
}

use std::path::PathBuf;
use Derive::Channel::Extract;
use Derive::Channel::Extract::RouteTable;
use Derive::Define;
use Derive::Handler;
use Derive::SkyChannel;
use Derive::Stub;
