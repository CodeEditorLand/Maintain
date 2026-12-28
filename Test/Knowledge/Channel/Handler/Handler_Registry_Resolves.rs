//! # Test::Knowledge::Channel::Handler::Handler_Registry_Resolves: The handler registry keeps its 287-row pin and every ARRT row resolves to

/// The handler registry keeps its 287-row pin and every ARRT row resolves to
/// the wire the registry records.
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

	let Wires = HandlerExtract::Record::WireTable::Fn(&Vocabulary, &Channel);

	let Text = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json",
	))
	.expect("the handler registry is readable");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the handler registry is JSON");

	assert_eq!(
		Value["Total"].as_u64(),

		Some(287),

		"the handler registry Total pin changed"
	);

	let Rows = Value["Handlers"].as_array().expect("the handler registry rows");

	assert_eq!(Rows.len(), 287, "the handler registry row pin changed");

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let mut Unresolved:Vec<String> = Vec::new();

	for Row in Rows {
		let Module = Row["Module"].as_str().unwrap_or("");

		if Module.is_empty() {
			continue;
		}

		let Path = format!("{Base}/{}.rs", Module.replace("::", "/"));

		match HandlerExtract::Read::Join::Fn(
			"pub async fn Fn() {}\n",

			&Path,

			&Wires,
		) {
			Ok(Found)

				if Found.first().map(|Each| Each.WireName.as_str())

					== Row["WireName"].as_str() => {},

			Ok(Found) => {
				Unresolved.push(format!(
					"{Module}: got {:?}, expected {:?}",

					Found.first().map(|Each| Each.WireName.as_str()),

					Row["WireName"].as_str()
				))
			},

			Err(Errors) => {
				Unresolved.push(format!("{Module}: {}", Errors.join("; ")))
			},
		}
	}

	assert!(
		Unresolved.is_empty(),

		"{} handler registry rows do not resolve to their wire: {Unresolved:?}",

		Unresolved.len()
	);
}

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{
	Codegen::Sync::{
		Registry::{Channel as ChannelMirror, SkyEvent as SkyEventMirror},
		Relative,
		Walk,
	},
	Derive::{
		Channel::Extract,
		Handler::Extract as HandlerExtract,
		SkyChannel::Extract as SkyChannelExtract,
	},
};
