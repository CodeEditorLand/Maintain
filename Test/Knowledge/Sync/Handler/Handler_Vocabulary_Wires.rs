//! # Test::Knowledge::Sync::Handler::Handler_Vocabulary_Wires: An ARRT handler row resolves to the real IPC vocabulary wire when its

/// An ARRT handler row resolves to the real IPC vocabulary wire when its
/// normalised module name matches, including acronym spellings, and falls
/// back to the path-derived wire when no vocabulary wire matches.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Vocabulary = std::fs::read_to_string(
		Root.join("../../Substrate/Store/Source/Foundation/Vocabulary.rs"),
	)
	.expect("the IPC vocabulary is readable");

	let Channel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),
	)
	.expect("the channel table is readable");

	let Land = Root.join("../..");

	let Dispatcher = std::fs::read_to_string(
		Land.join(Handler::Extract::Record::Dispatch::Dispatcher),
	)
	.expect("the Mountain dispatcher is readable");

	let Wires = Handler::Extract::Record::WireTable::Derived(
		&Vocabulary,
		&Channel,
		&Dispatcher,
		&Land.join("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers"),
	)
	.expect("the dispatcher pins derive");

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Wire = |Path:&str| -> String {
		Handler::Extract::Read::Join::Fn(
			"pub async fn Fn() {}\n",
			&format!("{Base}/{Path}"),
			&Wires,
		)
		.expect("the fixture parses")
		.first()
		.expect("one row")
		.WireName
		.clone()
	};

	assert_eq!(Wire("Terminal/TerminalCreate.rs"), "terminal:create");

	assert_eq!(
		Wire("Terminal/LocalPTYCreateProcess.rs"),
		"localPty:createProcess"
	);

	assert_eq!(Wire("Model/TextfileRead.rs"), "textFile:read");

	assert_eq!(Wire("UI/WorkSpacesGetFolders.rs"), "workspaces:getFolders");

	assert_eq!(
		Wire("Workspaces/EnterWorkSpace.rs"),
		"workspaces:enterWorkspace"
	);

	assert_eq!(Wire("Commands/Execute.rs"), "commands:execute");

	assert_eq!(
		Wire("Utilities/LocalhostURL/Get.rs"),
		"utilities:localhostURL:get",
		"an unmatched module keeps its path-derived wire"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
