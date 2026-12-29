//! # Test::Knowledge::Channel::Table::Alias_Parity: The generators read the Common alias consts and apply the declared

/// The generators read the Common alias consts and apply the declared
/// TypeScript spelling to both mirrors.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let CommonChannel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),
	)
	.expect("the channel source is readable");

	let CommonChannelAliases = std::fs::read_to_string(
		Root.join(
			"../Common/Configuration/Source/Workbench/IPC/Channel/Test/Support/Aliases.rs",
		),
	)
	.expect("the channel alias table is readable");

	let ChannelAliases = Extract::Aliases::Fn(
		&CommonChannelAliases,
		"Channel/Test/Support/Aliases.rs",
		"Const",
	)
	.expect("the channel aliases are extracted");

	assert!(
		ChannelAliases.contains(&(
			"LanguagesGetEncodedLanguageID".to_string(),
			"LanguagesGetEncodedLanguageId".to_string(),
		)),
		"the channel alias ledger is the one Common declares"
	);

	assert_eq!(
		Extract::Fn::Fn(&CommonChannel, "Channel.rs", "DefineChannels")
			.expect("the channel table is extracted")
			.len(),
		588,
		"the channel table pin changed"
	);

	let Channel =
		ChannelMirror::Fn::Fn(&Land).expect("the channel mirror renders");

	for (RustName, TypeScript) in &ChannelAliases {
		assert!(
			Channel.Text.contains(&format!("\t{TypeScript}: ")),
			"the channel mirror omits the declared TypeScript alias \
			 {TypeScript}"
		);

		assert!(
			!Channel.Text.contains(&format!("\t{RustName}: ")),
			"the channel mirror kept the Rust spelling {RustName} instead of \
			 its declared alias"
		);
	}

	let CommonSkyEvent = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/Workbench/IPC/SkyEvent.rs"),
	)
	.expect("the Sky event source is readable");

	let SkyEventAliases =
		Extract::Aliases::Fn(&CommonSkyEvent, "SkyEvent.rs", "Aliases")
			.expect("the Sky event aliases are extracted");

	assert!(
		SkyEventAliases.contains(&(
			"TerminalProcessID".to_string(),
			"TerminalProcessId".to_string(),
		)),
		"the Sky event alias ledger is the one Common declares"
	);

	assert_eq!(
		Extract::Fn::Fn(&CommonSkyEvent, "SkyEvent.rs", "DefineSkyEvents")
			.expect("the Sky event table is extracted")
			.len(),
		192,
		"the Sky event table pin changed"
	);

	let SkyEvent =
		SkyEventMirror::Fn::Fn(&Land).expect("the Sky event mirror renders");

	for (RustName, TypeScript) in &SkyEventAliases {
		assert!(
			SkyEvent.Text.contains(&format!("\t{TypeScript}: ")),
			"the Sky event mirror omits the declared TypeScript alias \
			 {TypeScript}"
		);

		assert!(
			!SkyEvent.Text.contains(&format!("\t{RustName}: ")),
			"the Sky event mirror kept the Rust spelling {RustName} instead of \
			 its declared alias"
		);
	}
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
