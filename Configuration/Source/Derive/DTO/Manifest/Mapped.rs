//! # Derive::DTO::Manifest::Mapped: One Mountain wire type already mapped to a Common DTO.
//!
//! ## Contract
//!
//! - `Struct`: One Mountain wire type already mapped to a Common DTO.
//! - `Const`: Every Mapped row in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain wire type already mapped to a Common DTO.
#[derive(Debug, Clone, Copy)]
pub struct Struct {
	/// Mountain source path, repo-relative.
	pub Path:&'static str,

	/// The serde-derived Rust item name.
	pub Struct:&'static str,

	/// The Common target (`Family::DTO::Struct`).
	pub Common:&'static str,

	/// Migration mode (`Alias` or `Adapt`).
	pub Mode:&'static str,
}

/// Every Mountain wire type mapped to a Common DTO, in manifest order.
pub const Const:&[Struct] = &[
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/WorkSpaceFolderStateDTO.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Folder::WorkspaceFolder::Struct",

		Mode:"Adapt",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationData.rs",

		Struct:"Struct",

		Common:"Decoration::DTO::FileDecoration",

		Mode:"Adapt",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCRangeDTO.rs",

		Struct:"Struct",

		Common:"LanguageFeature::DTO::Span::Range::Struct",

		Mode:"Adapt",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestRunStatus.rs",

		Struct:"Enum",

		Common:"Testing::DTO::Item::TestResultState::Enum",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchQuery.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Search::TextSearch::TextSearchQuery::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Binary/IPC/Workspace/WorkSpaceFolderCommand/WorkSpaceFolderPayload.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Folder::WorkspaceFolder::Struct",

		Mode:"Adapt",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchOptions.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Match::TextSearchRequestOptions::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/ColumnRange.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Match::ColumnRange::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/CaptureGroup.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Match::CaptureGroup::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextMatch.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Match::TextMatch::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/FileMatch.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Match::FileMatch::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/RPC/Service/Workspace/WorkspaceFolder.rs",

		Struct:"Struct",

		Common:"Workspace::DTO::Folder::WorkspaceFolderRef::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WindowStateDTO.rs",

		Struct:"Struct",

		Common:"Window::DTO::State::WindowStateSnapshot::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Marker/MarkerDataDTO.rs",

		Struct:"Struct",

		Common:"Diagnostic::DTO::MarkerData::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCModelContentChangeDTO.rs",

		Struct:"Struct",

		Common:"Document::DTO::ModelContentChange::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/RPC/Service/Workspace/TextDocumentInfo.rs",

		Struct:"Struct",

		Common:"Document::DTO::TextDocumentInfo::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/BreakpointEntry.rs",

		Struct:"Struct",

		Common:"Debug::DTO::Breakpoint::BreakpointEntry::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestResult.rs",

		Struct:"Struct",

		Common:"Testing::DTO::Run::TestResult::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationUpdate.rs",

		Struct:"Struct",

		Common:"Configuration::DTO::Update::Struct",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationScope.rs",

		Struct:"Enum",

		Common:"Configuration::DTO::ProviderScope::Enum",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/SeverityLevel.rs",

		Struct:"Enum",

		Common:"IPC::DTO::HealthStatus::SeverityLevel::Enum",

		Mode:"Alias",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/Common/MessageType/MessagePriority.rs",

		Struct:"Enum",

		Common:"IPC::DTO::MessageType::MessagePriority::Enum",

		Mode:"Alias",
	},
];
