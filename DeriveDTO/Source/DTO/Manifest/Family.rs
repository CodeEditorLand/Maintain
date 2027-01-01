//! # DeriveDTO::DTO::Manifest::Family: One Common DTO family in the typed family table.
//!
//! ## Contract
//!
//! - `ManifestFamilyRow`: One Common DTO family in the typed family table.
//! - `Const`: Every Common DTO family in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Common DTO family in the typed family table.
#[derive(Debug, Clone, Copy)]
pub struct ManifestFamilyRow {

	/// Struct module name (`Workspace`, `LanguageFeature`, ...).
	pub Name:&'static str,

	/// The family's DTO declaration file, repo-relative.
	pub Source:&'static str,

	/// DTO data types relative to `Struct::DTO`.
	pub Structs:&'static [&'static str],

	/// Planned generated outputs for Sky and Mountain.
	pub Outputs:Outputs,
}

/// Every Common DTO family in manifest order.
pub const Const:&[ManifestFamilyRow] = &[
	ManifestFamilyRow {

		Name:"Authentication",

		Source:"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",

		Structs:&[
			"Account::AuthenticationAccount::AccountAuthenticationAccount",

			"Session::AuthenticationSession::SessionAuthenticationSession",

			"Account::AuthenticationProviderOptions::AccountAuthenticationProviderOptions",

			"Session::AuthenticationSessionOptions::SessionAuthenticationSessionOptions",

			"Session::AuthenticationSessionChangeEvent::SessionAuthenticationSessionChangeEvent",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Authentication.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Authentication.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Chat",

		Source:"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",

		Structs:&[
			"Session::ChatSessionStatus::SessionChatSessionStatus",

			"Session::ChatCopyKind::SessionChatCopyKind",

			"Session::ChatParticipant::SessionChatParticipant",

			"Session::ChatSessionItem::SessionChatSessionItem",

			"Session::ChatSession::SessionChatSession",

			"Session::ChatRequest::SessionChatRequest",

			"Session::ChatResponse::SessionChatResponse",

			"Session::ChatDebugEvent::SessionChatDebugEvent",

			"Resource::ChatResource::ResourceChatResource",

			"Resource::ChatCustomAgent::ResourceChatCustomAgent",

			"Resource::ChatInstruction::ResourceChatInstruction",

			"Resource::ChatSkill::ResourceChatSkill",

			"Resource::ChatSlashCommand::ResourceChatSlashCommand",

			"Resource::ChatHook::ResourceChatHook",

			"Resource::ChatPlugin::ResourceChatPlugin",

			"Quota::ChatQuotaSnapshot::QuotaChatQuotaSnapshot",

			"Quota::ChatRateLimitSnapshot::QuotaChatRateLimitSnapshot",

			"Quota::ChatQuotaSnapshots::QuotaChatQuotaSnapshots",

			"Resource::ChatStatusItem::ResourceChatStatusItem",

			"Quota::RemoteAgentHost::QuotaRemoteAgentHost",

			"Quota::ChatMappedEditsRequest::QuotaChatMappedEditsRequest",

			"Quota::ChatMappedEditsResult::QuotaChatMappedEditsResult",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Chat.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Chat.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Comments",

		Source:"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",

		Structs:&[
			"Thread::CommentMode::ThreadCommentMode",

			"Thread::CommentThreadState::ThreadCommentThreadState",

			"Thread::CommentThreadCollapsibleState::ThreadCommentThreadCollapsibleState",

			"Thread::CommentThreadApplicability::ThreadCommentThreadApplicability",

			"Content::CommentAuthorInformation::ContentCommentAuthorInformation",

			"Content::Comment::ContentComment",

			"Thread::CommentThread::ThreadCommentThread",

			"Thread::CommentThreadUpdate::ThreadCommentThreadUpdate",

			"Thread::CommentThreadChangeEvent::ThreadCommentThreadChangeEvent",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Comments.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Comments.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Configuration",

		Source:"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",

		Structs:&[
			"Initialization::DTOInitialization",

			"InspectResult::DTOInspectResult",

			"Overrides::DTOOverrides",

			"ProviderScope::DTOProviderScope",

			"Scope::DTOScopeEnum",

			"Target::Enum",

			"Update::DTOUpdateRow",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Configuration.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Configuration.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Debug",

		Source:"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",

		Structs:&[
			"Session::DebugConfigurationProviderTriggerKind::SessionDebugConfigurationProviderTriggerKind",

			"Session::DebugSession::SessionDebugSession",

			"Breakpoint::Breakpoint::BreakpointBreakpoint",

			"Breakpoint::SourceBreakpoint::BreakpointSourceBreakpoint",

			"Breakpoint::FunctionBreakpoint::BreakpointFunctionBreakpoint",

			"Adapter::DebugAdapterExecutable::AdapterDebugAdapterExecutable",

			"Adapter::DebugAdapterServer::AdapterDebugAdapterServer",

			"Adapter::DebugAdapterNamedPipeServer::AdapterDebugAdapterNamedPipeServer",

			"Adapter::DebugAdapterDescriptor::AdapterDebugAdapterDescriptor",

			"Inspect::DebugStackFrame::InspectDebugStackFrame",

			"Inspect::DebugThread::InspectDebugThread",

			"Inspect::DebugScope::InspectDebugScope",

			"Inspect::DebugVariable::InspectDebugVariable",

			"Session::DebugSessionCustomEvent::SessionDebugSessionCustomEvent",

			"Session::DebugSessionOptions::SessionDebugSessionOptions",

			"Session::DebugConsoleMessage::SessionDebugConsoleMessage",

			"Breakpoint::BreakpointEntry::BreakpointBreakpointEntry",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Debug.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Debug.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Decoration",

		Source:"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",

		Structs:&["FileDecoration"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Decoration.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Decoration.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Diagnostic",

		Source:"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",

		Structs:&[
			"DiagnosticChangeEvent::DTODiagnosticChangeEvent",

			"DiagnosticCollection::DTODiagnosticCollection",

			"MarkerData::DTOMarkerData",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Diagnostic.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Diagnostic.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Document",

		Source:"Element/Common/Configuration/Source/Contract/Document/DTO.rs",

		Structs:&["ModelContentChange::DTOModelContentChange", "TextDocumentInfo::DTOTextDocumentInfo"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Document.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Document.rs",
		},
	},

	ManifestFamilyRow {

		Name:"DTO",

		Source:"Element/Common/Configuration/Source/Runtime/DTO.rs",

		Structs:&["RuntimeDTO"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/DTO.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/DTO.rs",
		},
	},

	ManifestFamilyRow {

		Name:"FileSystem",

		Source:"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",

		Structs:&[
			"Stat::Mapping::Loss",

			"Stat::Mapping::Field",

			"Stat::DTOStat",

			"Type::Bits::Record::BitsRecordRow",

			"Type::ContractDTOEnum",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/FileSystem.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/FileSystem.rs",
		},
	},

	ManifestFamilyRow {

		Name:"IPC",

		Source:"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",

		Structs:&[
			"HealthStatus::SeverityLevel::HealthStatusSeverityLevel",

			"MessageType::MessagePriority::MessageTypeMessagePriority",

			"Target::Enum",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/IPC.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/IPC.rs",
		},
	},

	ManifestFamilyRow {

		Name:"LanguageFeature",

		Source:"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",

		Structs:&[
			"Completion::CompletionContext::Struct",

			"Completion::CompletionContext::TriggerKind::CompletionContextTriggerKind",

			"Completion::CompletionItem::CompletionCompletionItem",

			"Completion::CompletionList::DTOCompletionList",

			"Span::HoverResult::DTOHoverResult",

			"Span::MarkdownString::DTOMarkdownString",

			"Span::Location::Struct",

			"Language::LanguageStatusItem::LanguageStatusSeverity::LanguageStatusItemLanguageStatusSeverity",

			"Language::LanguageStatusItem::DTOLanguageStatusItem",

			"Span::Position::Struct",

			"Language::ProviderType::DTOProviderType",

			"Span::Range::Struct",

			"Span::TextEdit::Struct",

			"Language::SyntaxHighlighting::SyntaxHighlightingTokenFontStyle::SyntaxHighlightingSyntaxHighlightingTokenFontStyle",

			"Language::SyntaxHighlighting::Token::SyntaxHighlightingToken",

			"Language::SyntaxHighlighting::DTOSyntaxHighlighting",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/LanguageFeature.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/LanguageFeature.rs",
		},
	},

	ManifestFamilyRow {

		Name:"LanguageModel",

		Source:"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",

		Structs:&[
			"Chat::LanguageModelChatMessageRole::ChatLanguageModelChatMessageRole",

			"Chat::LanguageModelChatMessage::ChatLanguageModelChatMessage",

			"Chat::LanguageModelChatTool::ChatLanguageModelChatTool",

			"Chat::LanguageModelToolCall::ChatLanguageModelToolCall",

			"Chat::LanguageModelToolResult::ChatLanguageModelToolResult",

			"Tool::MCPStdioServerDefinition::ToolMCPStdioServerDefinition",

			"Tool::MCPHTTPServerDefinition::ToolMCPHTTPServerDefinition",

			"Tool::LanguageModelToolInformation::ToolLanguageModelToolInformation",

			"Tool::LanguageModelToolDefinition::ToolLanguageModelToolDefinition",

			"Tool::LanguageModelProxy::ToolLanguageModelProxy",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/LanguageModel.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/LanguageModel.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Localization",

		Source:"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",

		Structs:&["Bundle::DTOBundle", "Locale::DTOLocale"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Localization.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Localization.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Notebook",

		Source:"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",

		Structs:&[
			"Cell::NotebookCellKind::CellNotebookCellKind",

			"Cell::NotebookCellExecutionState::CellNotebookCellExecutionState",

			"Document::NotebookControllerAffinity::DocumentNotebookControllerAffinity",

			"Document::NotebookRange::DocumentNotebookRange",

			"Cell::NotebookCellData::CellNotebookCellData",

			"Document::NotebookData::DocumentNotebookData",

			"Cell::NotebookCellOutput::CellNotebookCellOutput",

			"Cell::NotebookCellOutputItem::CellNotebookCellOutputItem",

			"Cell::NotebookCell::CellNotebookCell",

			"Document::NotebookDocument::DocumentNotebookDocument",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Notebook.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Notebook.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Progress",

		Source:"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",

		Structs:&["ProgressLocation::DTOProgressLocation", "ProgressOptions::DTOProgressOptions"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Progress.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Progress.rs",
		},
	},

	ManifestFamilyRow {

		Name:"SourceControlManagement",

		Source:"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",

		Structs:&[
			"Create::DTOCreate",

			"Group::DTOGroup",

			"GroupUpdate::DTOGroupUpdate",

			"InputBox::DTOInputBoxRow",

			"Provider::DTOProviderRow",

			"QuickDiff::QuickDiffProvider::QuickDiffQuickDiffProvider",

			"QuickDiff::QuickDiffState::QuickDiffQuickDiffState",

			"Resource::DTOResource",

			"Update::DTOUpdateRowType",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/SourceControlManagement.rs",
		},
	},

	ManifestFamilyRow {

		Name:"StatusBar",

		Source:"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",

		Structs:&["StatusBarDTORow"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/StatusBar.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/StatusBar.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Storage",

		Source:"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",

		Structs:&["StorageChangeEvent::DTOStorageChangeEvent", "StorageEntry::DTOStorageEntry"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Storage.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Storage.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Tasks",

		Source:"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",

		Structs:&[
			"Option::TaskScope::OptionTaskScope",

			"Option::TaskRevealKind::OptionTaskRevealKind",

			"Option::TaskPanelKind::OptionTaskPanelKind",

			"Option::TaskRunOn::OptionTaskRunOn",

			"Option::TaskPresentationOptions::OptionTaskPresentationOptions",

			"Execution::Task::ExecutionTaskRow",

			"Execution::TaskExecution::ExecutionTaskExecution",

			"Execution::TaskProcess::ExecutionTaskProcess",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Tasks.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Tasks.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Testing",

		Source:"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",

		Structs:&[
			"Item::TestRunProfileKind::ItemTestRunProfileKind",

			"Item::TestResultState::ItemTestResultState",

			"Item::TestItem::ItemTestItem",

			"Item::TestRunRequest::ItemTestRunRequest",

			"Item::TestMessage::ItemTestMessage",

			"Item::TestMessageStackFrame::ItemTestMessageStackFrame",

			"Item::TestCoverageCount::ItemTestCoverageCount",

			"Run::TestRun::RunTestRun",

			"Run::TestResult::RunTestResult",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Testing.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Testing.rs",
		},
	},

	ManifestFamilyRow {

		Name:"TreeView",

		Source:"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",

		Structs:&["Item::DTOItemRow", "Options::DTOOptionsRow"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/TreeView.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/TreeView.rs",
		},
	},

	ManifestFamilyRow {

		Name:"UserInterface",

		Source:"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",

		Structs:&[
			"Dialogs::Dialog::DTODialog",

			"Dialogs::FileFilter::DTOFileFilter",

			"Prompts::InputBox::Struct",

			"Dialogs::Message::Struct",

			"Dialogs::Severity::DTOSeverityEnum",

			"Dialogs::OpenDialog::DTOOpenDialog",

			"Prompts::QuickPickItem::DTOQuickPickItem",

			"Prompts::QuickPick::DTOQuickPick",

			"Dialogs::SaveDialog::DTOSaveDialog",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/UserInterface.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/UserInterface.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Webview",

		Source:"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",

		Structs:&["WebviewDTORow"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Webview.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Webview.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Window",

		Source:"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",

		Structs:&[
			"Tab::TabInputKind::TabTabInputKind",

			"State::ColorThemeKind::StateColorThemeKind",

			"Editor::TextEditorSelectionChangeKind::EditorTextEditorSelectionChangeKind",

			"Editor::TextEditorRevealType::EditorTextEditorRevealType",

			"Tab::Tab::TabTab",

			"Tab::TabGroup::TabTabGroup",

			"Tab::TabGroups::TabTabGroups",

			"Editor::TextEditor::EditorTextEditor",

			"State::WindowState::StateWindowState",

			"State::ColorTheme::StateColorTheme",

			"Session::BrowserTab::SessionBrowserTab",

			"Session::QuickPickSession::SessionQuickPickSession",

			"Session::InputBoxSession::SessionInputBoxSession",

			"Link::LinkPresentationStatus::LinkLinkPresentationStatus",

			"Link::LinkPresentationChanges::LinkLinkPresentationChanges",

			"Link::LinkPresentationData::LinkLinkPresentationData",

			"Link::LinkPresentationRule::LinkLinkPresentationRule",

			"Share::ShareProvider::ShareShareProvider",

			"Share::ShareableItem::ShareShareableItem",

			"Share::ProfileContentHandler::ShareProfileContentHandler",

			"State::WindowStateSnapshot::StateWindowStateSnapshot",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Window.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Window.rs",
		},
	},

	ManifestFamilyRow {

		Name:"Workspace",

		Source:"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",

		Structs:&[
			"Folder::WorkspaceFolder::FolderWorkspaceFolder",

			"Folder::WorkspaceFoldersChangeEvent::FolderWorkspaceFoldersChangeEvent",

			"FileEvent::FileCreateEvent::FileEventFileCreateEvent",

			"FileEvent::FileDeleteEvent::FileEventFileDeleteEvent",

			"FileEvent::FileRenamePair::FileEventFileRenamePair",

			"FileEvent::FileRenameEvent::FileEventFileRenameEvent",

			"TextDiff::TextDiffOptions::TextDiffTextDiffOptions",

			"TextDiff::TextDiffInnerChange::TextDiffTextDiffInnerChange",

			"TextDiff::TextDiffChange::TextDiffTextDiffChange",

			"TextDiff::TextDiffMove::TextDiffTextDiffMove",

			"TextDiff::TextDiffComplete::TextDiffTextDiffComplete",

			"TextDiff::TextDiffResponse::TextDiffTextDiffResponse",

			"Search::FileSearch::FindFiles2Options::SearchFindFiles2Options",

			"Search::FileSearch::ExcludeSettingOptions::SearchExcludeSettingOptions",

			"Folder::WorkspaceEditUndoStep::FolderWorkspaceEditUndoStep",

			"Folder::RemoteExecServer::FolderRemoteExecServer",

			"Search::Shared::SearchOptions::SearchSearchOptions",

			"Search::FileSearch::FileSearchQuery::SearchFileSearchQuery",

			"Search::FileSearch::FileSearchOptions::SearchFileSearchOptions",

			"Search::TextSearch::TextSearchQuery::Struct",

			"Search::TextSearch::TextSearchPreviewOptions::SearchTextSearchPreviewOptions",

			"Search::TextSearch::TextSearchOptions::Struct",

			"Match::TextSearchRequestOptions::MatchTextSearchRequestOptions",

			"Search::TextSearch::TextSearchResult::SearchTextSearchResult",

			"Search::TextSearch::TextSearchComplete::SearchTextSearchComplete",

			"Match::ColumnRange::MatchColumnRange",

			"Match::CaptureGroup::MatchCaptureGroup",

			"Match::TextMatch::MatchTextMatch",

			"Match::FileMatch::MatchFileMatch",

			"Folder::WorkspaceFolderRef::FolderWorkspaceFolderRef",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Workspace.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Workspace.rs",
		},
	},
];


/// Validates one ManifestFamilyRow row: Name is required.
pub fn Validate_ManifestFamilyRow(Body:&ManifestFamilyRow) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveDTOManifestFamilyRow: Name is required"));
	}

	Ok(())
}

// Canonical DeriveDTOManifestFamilyRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestFamilyRowKind,

	"DeriveDTOManifestFamilyRow",

	ManifestFamilyRow,

	Columns = ["Name", "Source", "Structs", "Outputs"],

	Validate = Validate_ManifestFamilyRow
);

/// Canonical Container row for one ManifestFamilyRow.
pub type ManifestFamilyRowContainer = Carrier::Row<ManifestFamilyRowKind>;

impl ManifestFamilyRow {

	/// Wraps this ManifestFamilyRow row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestFamilyRowContainer {
		ManifestFamilyRowContainer::From_Body(format!("DeriveDTOManifestFamilyRow:{}", self.Name), self.clone())
	}
}

use crate::DTO::Manifest::Outputs::ManifestOutputs as Outputs;
