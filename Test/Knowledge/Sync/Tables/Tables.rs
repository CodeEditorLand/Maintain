//! # Test::Knowledge::Sync::Tables::Tables: Read the canonical IPC descriptor channel table and route metadata.

/// Read the canonical IPC descriptor channel table and route metadata.
#[test]
fn Read_Pinned_Common_Channel_Table_And_Route_Metadata() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Channels = Common::IPC::Descriptor::Table::Channels();

	assert!(
		Channels.len() > 100,
		"the descriptor channel table carries the whole registry, not a fragment"
	);

	assert!(
		Channels.iter().any(|Each| {
			Each.Variant == "CommandsExecute" && Each.Wire == "commands:execute"
		}),
		"the command channel is recorded by its variant"
	);

	let Routes = Common::IPC::Descriptor::Table::Routes();

	assert!(
		Routes.iter().any(|Each| matches!(Each.Route, Some(Common::IPC::Descriptor::Route::Alias { Channel: "localFilesystem", Prefix: "file" }))),
		"the filesystem alias row is owned by the descriptor table"
	);

	assert!(
		Routes.iter().any(|Each| matches!(Each.Route, Some(Common::IPC::Descriptor::Route::Predicate { Prefix: "extensionHostStarter" }))),
		"the extension-host prefix is owned by the descriptor table"
	);

	assert!(
		Routes.iter().any(|Each| matches!(Each.Route, Some(Common::IPC::Descriptor::Route::Tier { Prefix: "file", Capability: "FileSystem" }))),
		"the file tier capability is owned by the descriptor table"
	);

	assert!(
		Routes.iter().any(|Each| matches!(Each.Route, Some(Common::IPC::Descriptor::Route::Swallow { Channel: "statusbar:set", Kind: "Native", Owner: "Wind" }))),
		"the status bar swallow row is owned by the descriptor table"
	);

	assert!(
		Define::Extract::Fn::Fn(
			&std::fs::read_to_string(Root.join(
				"../Common/Configuration/Source/Runtime/Build/Define/Table.rs"
			),)
			.expect("the define table is readable"),
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
			&Root.join("../.."),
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
}

use std::path::PathBuf;

use ::Derive::Define;
