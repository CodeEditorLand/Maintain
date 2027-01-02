//! # Test::Knowledge::Channel::Handler::Handler_Registry_Resolves: Every derived ARRT row resolves to its recorded wire and the generated IPC module wiring resolves through the derived SourceInventory
//!
//! The test checks the derived handler/fact rows against their recorded wires
//! and verifies generated IPC module wiring through the typed `SourceInventory`
//! module facts; no source text scan or hand module-name matcher remains.

/// Every derived ARRT row resolves to the wire the registry records, the
/// registry is non-empty, and the generated IPC registry modules resolve
/// through the derived SourceInventory module rows.
#[test]
fn Handler_Registry_Resolves() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Vocabulary =
		Root.join("../../Substrate/Store/Source/Foundation/Vocabulary.rs");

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
		&Land.join(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",
		),
	)
	.expect("the dispatcher pins derive");

	let Rows = DeriveTransport::Transport::Extract::Entry::Handlers::Fn(
		&Root.join("../.."),
	)
	.expect("the handler registry is readable");

	assert!(!Rows.is_empty(), "the handler registry is non-empty");

	let LandRoot = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Snapshot = Source_Query::Snapshot(&LandRoot).expect("source inventory snapshot");

	let Ipc_Path = "Element/Mountain/Configuration/Source/IPC.rs";

	let Generated_Path = "Element/Mountain/Configuration/Source/IPC/Generated.rs";

	let Generated_Target = Source_Query::Require_Module_Target(&Snapshot, Ipc_Path, "Generated")
		.expect("Mountain IPC.rs declares Generated");

	assert_eq!(Generated_Target, Generated_Path, "IPC.rs must wire the generated IPC registry index");

	let Handler_Path = "Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs";

	let Discard_Path = "Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs";

	for (Name, Path) in [("HandlerRegistry", Handler_Path), ("DiscardVocabulary", Discard_Path)] {
		let Target = Source_Query::Require_Module_Target(&Snapshot, Generated_Path, Name)
			.expect("IPC/Generated.rs declares every generated IPC table");

		assert_eq!(Target, Path, "IPC/Generated.rs must wire generated IPC table {Name}");

		assert!(
			Snapshot.File(Path).is_some(),
			"generated IPC table {Path} must be a derived source-inventory file"
		);
	}

	assert!(
		Source_Query::Require_Module_Target(&Snapshot, Generated_Path, "MissingNegativeControl").is_err(),
		"negative control: an undeclared generated IPC module must not resolve"
	);

	let Generated_Directory = "Element/Mountain/Configuration/Source/IPC/Generated/";

	let Declared: bbtree::unsync::BBTreeSet<&str> = Snapshot
		.Modules
		.iter()
		.filter(|Each| Each.Path.as_str() == Generated_Path)
		.filter_map(|Each| Each.Target.as_deref())
		.collect();

	let mut Generated_Files = 0usize;

	for File in &Snapshot.Files {
		let Path = File.Path.as_str();

		if !Path.starts_with(Generated_Directory) || !Path.ends_with(".rs") {
			continue;
		}

		assert!(
			Declared.contains(Path),
			"generated IPC module {Path} is not declared from {Generated_Path}"
		);

		Generated_Files += 1;
	}

	assert!(Generated_Files >= 2, "expected generated IPC registries under IPC/Generated");

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let mut Unresolved: Vec<String> = Vec::new();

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

use LibraryMaintain::Derivation::SourceInventory::Query as Source_Query;

use std::path::PathBuf;

use ::DeriveChannel::Channel::Extract;
use ::DeriveHandler::Handler::Extract;
