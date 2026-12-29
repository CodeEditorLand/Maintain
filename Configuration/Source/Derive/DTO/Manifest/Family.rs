//! # Derive::DTO::Manifest::Family: One Common DTO family in the typed family table.
//!
//! ## Contract
//!
//! - `Struct`: One Common DTO family in the typed family table.
//! - `Const`: Every Common DTO family in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Common DTO family in the typed family table.
#[derive(Debug, Clone, Copy)]
pub struct Struct {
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
pub const Const:&[Struct] = &[
	Struct {
		Name:"Authentication",

		Source:"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",

		Structs:&[
			"Account::AuthenticationAccount::Struct",
			"Session::AuthenticationSession::Struct",
			"Account::AuthenticationProviderOptions::Struct",
			"Session::AuthenticationSessionOptions::Struct",
			"Session::AuthenticationSessionChangeEvent::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Authentication.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Authentication.rs",
		},
	},
	Struct {
		Name:"Chat",

		Source:"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",

		Structs:&[
			"Session::ChatSessionStatus::Enum",
			"Session::ChatCopyKind::Enum",
			"Session::ChatParticipant::Struct",
			"Session::ChatSessionItem::Struct",
			"Session::ChatSession::Struct",
			"Session::ChatRequest::Struct",
			"Session::ChatResponse::Struct",
			"Session::ChatDebugEvent::Struct",
			"Resource::ChatResource::Struct",
			"Resource::ChatCustomAgent::Struct",
			"Resource::ChatInstruction::Struct",
			"Resource::ChatSkill::Struct",
			"Resource::ChatSlashCommand::Struct",
			"Resource::ChatHook::Struct",
			"Resource::ChatPlugin::Struct",
			"Quota::ChatQuotaSnapshot::Struct",
			"Quota::ChatRateLimitSnapshot::Struct",
			"Quota::ChatQuotaSnapshots::Struct",
			"Resource::ChatStatusItem::Struct",
			"Quota::RemoteAgentHost::Struct",
			"Quota::ChatMappedEditsRequest::Struct",
			"Quota::ChatMappedEditsResult::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Chat.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Chat.rs",
		},
	},
	Struct {
		Name:"Comments",

		Source:"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",

		Structs:&[
			"Thread::CommentMode::Enum",
			"Thread::CommentThreadState::Enum",
			"Thread::CommentThreadCollapsibleState::Enum",
			"Thread::CommentThreadApplicability::Enum",
			"Content::CommentAuthorInformation::Struct",
			"Content::Comment::Struct",
			"Thread::CommentThread::Struct",
			"Thread::CommentThreadUpdate::Struct",
			"Thread::CommentThreadChangeEvent::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Comments.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Comments.rs",
		},
	},
	Struct {
		Name:"Configuration",

		Source:"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",

		Structs:&[
			"Initialization::Struct",
			"InspectResult::Struct",
			"Overrides::Struct",
			"ProviderScope::Enum",
			"Scope::Enum",
			"Target::Enum",
			"Update::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Configuration.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Configuration.rs",
		},
	},
	Struct {
		Name:"Debug",

		Source:"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",

		Structs:&[
			"Session::DebugConfigurationProviderTriggerKind::Enum",
			"Session::DebugSession::Struct",
			"Breakpoint::Breakpoint::Struct",
			"Breakpoint::SourceBreakpoint::Struct",
			"Breakpoint::FunctionBreakpoint::Struct",
			"Adapter::DebugAdapterExecutable::Struct",
			"Adapter::DebugAdapterServer::Struct",
			"Adapter::DebugAdapterNamedPipeServer::Struct",
			"Adapter::DebugAdapterDescriptor::Enum",
			"Inspect::DebugStackFrame::Struct",
			"Inspect::DebugThread::Struct",
			"Inspect::DebugScope::Struct",
			"Inspect::DebugVariable::Struct",
			"Session::DebugSessionCustomEvent::Struct",
			"Session::DebugSessionOptions::Struct",
			"Session::DebugConsoleMessage::Struct",
			"Breakpoint::BreakpointEntry::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Debug.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Debug.rs",
		},
	},
	Struct {
		Name:"Decoration",

		Source:"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",

		Structs:&["FileDecoration"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Decoration.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Decoration.rs",
		},
	},
	Struct {
		Name:"Diagnostic",

		Source:"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",

		Structs:&[
			"DiagnosticChangeEvent::Struct",
			"DiagnosticCollection::Struct",
			"MarkerData::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Diagnostic.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Diagnostic.rs",
		},
	},
	Struct {
		Name:"Document",

		Source:"Element/Common/Configuration/Source/Contract/Document/DTO.rs",

		Structs:&["ModelContentChange::Struct", "TextDocumentInfo::Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Document.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Document.rs",
		},
	},
	Struct {
		Name:"DTO",

		Source:"Element/Common/Configuration/Source/Runtime/DTO.rs",

		Structs:&["Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/DTO.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/DTO.rs",
		},
	},
	Struct {
		Name:"FileSystem",

		Source:"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",

		Structs:&[
			"Stat::Mapping::Loss",
			"Stat::Mapping::Field",
			"Stat::Struct",
			"Type::Bits::Record::Struct",
			"Type::Enum",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/FileSystem.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/FileSystem.rs",
		},
	},
	Struct {
		Name:"IPC",

		Source:"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",

		Structs:&[
			"HealthStatus::SeverityLevel::Enum",
			"MessageType::MessagePriority::Enum",
			"Target::Enum",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/IPC.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/IPC.rs",
		},
	},
	Struct {
		Name:"LanguageFeature",

		Source:"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",

		Structs:&[
			"Completion::CompletionContext::Struct",
			"Completion::CompletionContext::TriggerKind::Enum",
			"Completion::CompletionItem::Struct",
			"Completion::CompletionList::Struct",
			"Span::HoverResult::Struct",
			"Span::MarkdownString::Struct",
			"Span::Location::Struct",
			"Language::LanguageStatusItem::LanguageStatusSeverity::Enum",
			"Language::LanguageStatusItem::Struct",
			"Span::Position::Struct",
			"Language::ProviderType::Enum",
			"Span::Range::Struct",
			"Span::TextEdit::Struct",
			"Language::SyntaxHighlighting::SyntaxHighlightingTokenFontStyle::Enum",
			"Language::SyntaxHighlighting::Token::Struct",
			"Language::SyntaxHighlighting::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/LanguageFeature.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/LanguageFeature.rs",
		},
	},
	Struct {
		Name:"LanguageModel",

		Source:"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",

		Structs:&[
			"Chat::LanguageModelChatMessageRole::Enum",
			"Chat::LanguageModelChatMessage::Struct",
			"Chat::LanguageModelChatTool::Struct",
			"Chat::LanguageModelToolCall::Struct",
			"Chat::LanguageModelToolResult::Struct",
			"Tool::MCPStdioServerDefinition::Struct",
			"Tool::MCPHTTPServerDefinition::Struct",
			"Tool::LanguageModelToolInformation::Struct",
			"Tool::LanguageModelToolDefinition::Struct",
			"Tool::LanguageModelProxy::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/LanguageModel.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/LanguageModel.rs",
		},
	},
	Struct {
		Name:"Localization",

		Source:"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",

		Structs:&["Bundle::Struct", "Locale::Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Localization.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Localization.rs",
		},
	},
	Struct {
		Name:"Notebook",

		Source:"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",

		Structs:&[
			"Cell::NotebookCellKind::Enum",
			"Cell::NotebookCellExecutionState::Enum",
			"Document::NotebookControllerAffinity::Enum",
			"Document::NotebookRange::Struct",
			"Cell::NotebookCellData::Struct",
			"Document::NotebookData::Struct",
			"Cell::NotebookCellOutput::Struct",
			"Cell::NotebookCellOutputItem::Struct",
			"Cell::NotebookCell::Struct",
			"Document::NotebookDocument::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Notebook.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Notebook.rs",
		},
	},
	Struct {
		Name:"Progress",

		Source:"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",

		Structs:&["ProgressLocation::Enum", "ProgressOptions::Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Progress.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Progress.rs",
		},
	},
	Struct {
		Name:"SourceControlManagement",

		Source:"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",

		Structs:&[
			"Create::Struct",
			"Group::Struct",
			"GroupUpdate::Struct",
			"InputBox::Struct",
			"Provider::Struct",
			"QuickDiff::QuickDiffProvider::Struct",
			"QuickDiff::QuickDiffState::Struct",
			"Resource::Struct",
			"Update::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/SourceControlManagement.rs",
		},
	},
	Struct {
		Name:"StatusBar",

		Source:"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",

		Structs:&["Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/StatusBar.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/StatusBar.rs",
		},
	},
	Struct {
		Name:"Storage",

		Source:"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",

		Structs:&["StorageChangeEvent::Struct", "StorageEntry::Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Storage.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Storage.rs",
		},
	},
	Struct {
		Name:"Tasks",

		Source:"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",

		Structs:&[
			"Option::TaskScope::Enum",
			"Option::TaskRevealKind::Enum",
			"Option::TaskPanelKind::Enum",
			"Option::TaskRunOn::Enum",
			"Option::TaskPresentationOptions::Struct",
			"Execution::Task::Struct",
			"Execution::TaskExecution::Struct",
			"Execution::TaskProcess::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Tasks.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Tasks.rs",
		},
	},
	Struct {
		Name:"Testing",

		Source:"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",

		Structs:&[
			"Item::TestRunProfileKind::Enum",
			"Item::TestResultState::Enum",
			"Item::TestItem::Struct",
			"Item::TestRunRequest::Struct",
			"Item::TestMessage::Struct",
			"Item::TestMessageStackFrame::Struct",
			"Item::TestCoverageCount::Struct",
			"Run::TestRun::Struct",
			"Run::TestResult::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Testing.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Testing.rs",
		},
	},
	Struct {
		Name:"TreeView",

		Source:"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",

		Structs:&["Item::Struct", "Options::Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/TreeView.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/TreeView.rs",
		},
	},
	Struct {
		Name:"UserInterface",

		Source:"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",

		Structs:&[
			"Dialogs::Dialog::Struct",
			"Dialogs::FileFilter::Struct",
			"Prompts::InputBox::Struct",
			"Dialogs::Message::Struct",
			"Dialogs::Severity::Enum",
			"Dialogs::OpenDialog::Struct",
			"Prompts::QuickPickItem::Struct",
			"Prompts::QuickPick::Struct",
			"Dialogs::SaveDialog::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/UserInterface.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/UserInterface.rs",
		},
	},
	Struct {
		Name:"Webview",

		Source:"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",

		Structs:&["Struct"],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Webview.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Webview.rs",
		},
	},
	Struct {
		Name:"Window",

		Source:"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",

		Structs:&[
			"Tab::TabInputKind::Enum",
			"State::ColorThemeKind::Enum",
			"Editor::TextEditorSelectionChangeKind::Enum",
			"Editor::TextEditorRevealType::Enum",
			"Tab::Tab::Struct",
			"Tab::TabGroup::Struct",
			"Tab::TabGroups::Struct",
			"Editor::TextEditor::Struct",
			"State::WindowState::Struct",
			"State::ColorTheme::Struct",
			"Session::BrowserTab::Struct",
			"Session::QuickPickSession::Struct",
			"Session::InputBoxSession::Struct",
			"Link::LinkPresentationStatus::Struct",
			"Link::LinkPresentationChanges::Struct",
			"Link::LinkPresentationData::Struct",
			"Link::LinkPresentationRule::Struct",
			"Share::ShareProvider::Struct",
			"Share::ShareableItem::Struct",
			"Share::ProfileContentHandler::Struct",
			"State::WindowStateSnapshot::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Window.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Window.rs",
		},
	},
	Struct {
		Name:"Workspace",

		Source:"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",

		Structs:&[
			"Folder::WorkspaceFolder::Struct",
			"Folder::WorkspaceFoldersChangeEvent::Struct",
			"FileEvent::FileCreateEvent::Struct",
			"FileEvent::FileDeleteEvent::Struct",
			"FileEvent::FileRenamePair::Struct",
			"FileEvent::FileRenameEvent::Struct",
			"TextDiff::TextDiffOptions::Struct",
			"TextDiff::TextDiffInnerChange::Struct",
			"TextDiff::TextDiffChange::Struct",
			"TextDiff::TextDiffMove::Struct",
			"TextDiff::TextDiffComplete::Struct",
			"TextDiff::TextDiffResponse::Struct",
			"Search::FileSearch::FindFiles2Options::Struct",
			"Search::FileSearch::ExcludeSettingOptions::Enum",
			"Folder::WorkspaceEditUndoStep::Struct",
			"Folder::RemoteExecServer::Struct",
			"Search::Shared::SearchOptions::Struct",
			"Search::FileSearch::FileSearchQuery::Struct",
			"Search::FileSearch::FileSearchOptions::Struct",
			"Search::TextSearch::TextSearchQuery::Struct",
			"Search::TextSearch::TextSearchPreviewOptions::Struct",
			"Search::TextSearch::TextSearchOptions::Struct",
			"Match::TextSearchRequestOptions::Struct",
			"Search::TextSearch::TextSearchResult::Struct",
			"Search::TextSearch::TextSearchComplete::Struct",
			"Match::ColumnRange::Struct",
			"Match::CaptureGroup::Struct",
			"Match::TextMatch::Struct",
			"Match::FileMatch::Struct",
			"Folder::WorkspaceFolderRef::Struct",
		],

		Outputs:Outputs {
			Sky:"Element/Sky/Source/Generated/DTO/Workspace.d.ts",

			Mountain:"Element/Mountain/Configuration/Generated/DTO/Workspace.rs",
		},
	},
];

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;
