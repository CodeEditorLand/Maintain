//! # Test::Knowledge::Channel::Handler::Handler_Registry_Resolves: Every derived ARRT row resolves to its recorded wire and every generated IPC registry table is declared from the Mountain IPC module tree

/// Every derived ARRT row resolves to the wire the registry records, the
/// registry is non-empty, and every generated IPC registry table is declared
/// from the Mountain IPC module tree; no hand count pin is stored.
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
		Land.join(HandlerExtract::Record::Dispatch::Dispatcher),
	)
	.expect("the Mountain dispatcher is readable");

	let Wires = HandlerExtract::Record::WireTable::Derived(
		&Vocabulary,
		&Channel,
		&Dispatcher,
		&Land.join("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers"),
	)
	.expect("the dispatcher pins derive");

	let Rows =
		DeriveTransport::Transport::Extract::Entry::Handlers::Fn(&Root.join("../.."))
			.expect("the handler registry is readable");

	assert!(!Rows.is_empty(), "the handler registry is non-empty");

	let Mountain = Root.join("../../Element/Mountain/Configuration/Source");

	let Ipc = std::fs::read_to_string(Mountain.join("IPC.rs"))
		.expect("Mountain IPC.rs is readable");

	assert!(
		Ipc.contains("pub mod Generated;"),
		"Mountain IPC.rs does not declare the generated IPC registry module"
	);

	let Module_Index = std::fs::read_to_string(Mountain.join("IPC/Generated.rs"))
		.expect("Mountain IPC Generated.rs is readable");

	assert!(
		Declares_Module(&Module_Index, "HandlerRegistry"),
		"HandlerRegistry.rs is not declared from IPC/Generated.rs"
	);

	assert!(
		Declares_Module(&Module_Index, "DiscardVocabulary"),
		"DiscardVocabulary.rs is not declared from IPC/Generated.rs"
	);

	assert!(
		!Declares_Module(&Module_Index, "MissingNegativeControl"),
		"negative control: an undeclared module must not match"
	);

	let mut Generated_Files = 0usize;

	for Entry in std::fs::read_dir(Mountain.join("IPC/Generated"))
		.expect("IPC/Generated directory is readable")
	{
		let Path = Entry.expect("generated IPC entry").path();

		if Path.extension().and_then(|Ext| Ext.to_str()) != Some("rs") {
			continue;
		}

		let Stem = Path
			.file_stem()
			.and_then(|Stem| Stem.to_str())
			.expect("generated IPC module stem");

		assert!(
			Declares_Module(&Module_Index, Stem),
			"generated IPC module {Stem} is not declared from IPC/Generated.rs"
		);

		Generated_Files += 1;
	}

	assert!(
		Generated_Files >= 2,
		"expected generated IPC registries under IPC/Generated"
	);

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let mut Unresolved:Vec<String> = Vec::new();

	for Row in &Rows {
		let Module = Row.Module.as_str();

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
					== Some(Row.WireName.as_str()) => {},

			Ok(Found) => {
				Unresolved.push(format!(
					"{Module}: got {:?}, expected {:?}",
					Found.first().map(|Each| Each.WireName.as_str()),
					Row.WireName.as_str()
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

/// Whether `Module_Index` declares `Name` as a public module line.
fn Declares_Module(Module_Index:&str, Name:&str) -> bool {
	let Expected = format!("pub mod {Name};");

	Module_Index.lines().any(|Line| Line.trim() == Expected.as_str())
}

use std::path::PathBuf;

use ::CodegenSync::Sync::Registry::{Channel as ChannelMirror, SkyEvent as SkyEventMirror};
use ::DeriveChannel::{Channel::Extract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
