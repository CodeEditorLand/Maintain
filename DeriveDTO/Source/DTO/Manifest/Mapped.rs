//! # DeriveDTO::DTO::Manifest::Mapped: One Mountain wire type already mapped to a Common DTO.
//!
//! ## Contract
//!
//! - `ManifestMapped`: One Mountain wire type already mapped to a Common DTO.
//! - `Const`: Every Mapped row in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain wire type already mapped to a Common DTO.
#[derive(Debug, Clone, Copy)]
pub struct ManifestMapped {
	/// Mountain source path, repo-relative.
	pub Path: &'static str,

	/// The serde-derived Rust item name.
	pub Struct: &'static str,

	/// The Common target (`Family::DTO::Struct`).
	pub Common: &'static str,

	/// Migration mode (`Alias` or `Adapt`).
	pub Mode: &'static str,
}

/// Every Mountain wire type mapped to a Common DTO, in manifest order.
pub const Const: &[ManifestMapped] = &[
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/WorkSpaceFolderStateDTO.rs",

		Struct: "WorkspaceWorkSpaceFolderStateDTORow",

		Common: "Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder",

		Mode: "Adapt",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationData.rs",

		Struct: "DecorationsDecorationDataRow",

		Common: "Decoration::DTO::FileDecoration",

		Mode: "Adapt",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCRangeDTO.rs",

		Struct: "DocumentRPCRangeDTORow",

		Common: "LanguageFeature::DTO::Span::Range::Struct",

		Mode: "Adapt",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestRunStatus.rs",

		Struct: "TestProviderTestRunStatusEnum",

		Common: "Testing::DTO::Item::TestResultState::ItemTestResultState",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchQuery.rs",

		Struct: "TypesTextSearchQueryRow",

		Common: "Workspace::DTO::Search::TextSearch::TextSearchQuery::SearchTextSearchQuery",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Binary/IPC/Workspace/WorkSpaceFolderCommand/WorkSpaceFolderPayload.rs",

		Struct: "WorkSpaceFolderCommandWorkSpaceFolderPayloadRow",

		Common: "Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder",

		Mode: "Adapt",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchOptions.rs",

		Struct: "TypesTextSearchOptionsRow",

		Common: "Workspace::DTO::Match::TextSearchRequestOptions::MatchTextSearchRequestOptions",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/ColumnRange.rs",

		Struct: "TypesColumnRangeRow",

		Common: "Workspace::DTO::Match::ColumnRange::MatchColumnRange",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/CaptureGroup.rs",

		Struct: "TypesCaptureGroupRow",

		Common: "Workspace::DTO::Match::CaptureGroup::MatchCaptureGroup",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextMatch.rs",

		Struct: "TypesTextMatchRow",

		Common: "Workspace::DTO::Match::TextMatch::MatchTextMatch",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/FileMatch.rs",

		Struct: "TypesFileMatchRow",

		Common: "Workspace::DTO::Match::FileMatch::MatchFileMatch",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Workspace/WorkspaceFolder.rs",

		Struct: "WorkspaceWorkspaceFolderRow",

		Common: "Workspace::DTO::Folder::WorkspaceFolderRef::FolderWorkspaceFolderRef",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WindowStateDTO.rs",

		Struct: "SurfaceWindowStateDTORow",

		Common: "Window::DTO::State::WindowStateSnapshot::StateWindowStateSnapshot",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCModelContentChangeDTO.rs",

		Struct: "DocumentRPCModelContentChangeDTORow",

		Common: "Document::DTO::ModelContentChange::DTOModelContentChange",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Workspace/TextDocumentInfo.rs",

		Struct: "WorkspaceTextDocumentInfoRow",

		Common: "Document::DTO::TextDocumentInfo::DTOTextDocumentInfo",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/BreakpointEntry.rs",

		Struct: "DebugBreakpointEntryRow",

		Common: "Debug::DTO::Breakpoint::BreakpointEntry::BreakpointBreakpointEntry",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestResult.rs",

		Struct: "TestProviderTestResultRow",

		Common: "Testing::DTO::Run::TestResult::RunTestResult",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationUpdate.rs",

		Struct: "ConfigurationConfigurationUpdateRow",

		Common: "Configuration::DTO::Update::DTOUpdateRow",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationScope.rs",

		Struct: "ConfigurationConfigurationScopeEnum",

		Common: "Configuration::DTO::ProviderScope::DTOProviderScope",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/SeverityLevel.rs",

		Struct: "HealthStatusSeverityLevelEnum",

		Common: "IPC::DTO::HealthStatus::SeverityLevel::HealthStatusSeverityLevel",

		Mode: "Alias",
	},
	ManifestMapped {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/MessageType/MessagePriority.rs",

		Struct: "MessageTypeMessagePriorityEnum",

		Common: "IPC::DTO::MessageType::MessagePriority::MessageTypeMessagePriority",

		Mode: "Alias",
	},
];

/// Validates one ManifestMapped row: Path is required.
pub fn Validate_ManifestMapped(Body: &ManifestMapped) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("DeriveDTOManifestMapped: Path is required"));
	}

	Ok(())
}

// Canonical DeriveDTOManifestMapped Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestMappedKind,
	"DeriveDTOManifestMapped",
	ManifestMapped,
	Columns = ["Path", "Struct", "Common", "Mode"],
	Validate = Validate_ManifestMapped
);

/// Canonical Container row for one ManifestMapped.
pub type ManifestMappedContainer = Carrier::Row<ManifestMappedKind>;

impl ManifestMapped {
	/// Wraps this ManifestMapped row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestMappedContainer {
		ManifestMappedContainer::From_Body(
			format!("DeriveDTOManifestMapped:{}", self.Path),
			self.clone(),
		)
	}
}
