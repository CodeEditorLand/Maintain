//! # Test::Knowledge::ExtractorEnvironment::Extractor::Handler_Pinned_TextfileRead: The pinned ARRT handler yields its export, module path, path-derived wire

/// The pinned ARRT handler yields its export, module path, path-derived wire
/// and vocabulary wire; the same source outside the handler tree yields no
/// row.
#[test]
fn Fn() {
	let Relative = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Model/Textfile/TextfileRead.rs";

	let Text = crate::Support::Land::Fn(Relative);

	let Rows = HandlerExtract::Read::Fn::Fn(&Text, Relative)
		.expect("the pinned handler parses");

	assert_eq!(Rows.len(), 1, "one ARRT export Fn is read");

	assert_eq!(Rows[0].FunctionName, "Fn");

	assert_eq!(Rows[0].Module, "Editor::Model::Textfile::TextfileRead");

	assert_eq!(Rows[0].WireName, "editor:model:textfile:textfileRead");

	assert!(
		HandlerExtract::Read::Join::Fn(
			&Text,
			Relative,
			&HandlerExtract::Record::WireTable::Derived(
				&crate::Support::Land::Fn(
					"Substrate/Store/Source/Foundation/Vocabulary.rs"
				),
				&crate::Support::Land::Fn(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs"
				),
				&crate::Support::Land::Fn(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs"
				),
				&std::path::PathBuf::from("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers")
			)
			.expect("the dispatcher pins derive")
		)
		.expect("the pinned handler parses with wires")
		.iter()
		.any(|Each| {
			Each.Module == "Editor::Model::Textfile::TextfileRead"
				&& Each.FunctionName == "Fn"
				&& Each.WireName == "textFile:read"
		}),
		"the vocabulary wire replaces the path-derived wire"
	);

	// Documented limit: an ARRT export is recognised only under
	// `WindServiceHandlers/`.
	let Outside = "Element/Mountain/Configuration/Source/Route/Record.rs";

	assert!(
		HandlerExtract::Read::Fn::Fn(&Text, Outside)
			.expect("the source parses")
			.is_empty(),
		"the same source outside the handler tree yields no ARRT row"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
