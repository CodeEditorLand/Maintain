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
			&HandlerExtract::Record::WireTable::Fn(
				&crate::Support::Land::Fn(
					"Substrate/Store/Source/Foundation/Vocabulary.rs"
				),
				&crate::Support::Land::Fn(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs"
				)
			)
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
	let Outside = "Element/Mountain/Configuration/Source/Model/TextfileRead.rs";

	assert!(
		HandlerExtract::Read::Fn::Fn(&Text, Outside)
			.expect("the source parses")
			.is_empty(),
		"the same source outside the handler tree yields no ARRT row"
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
