//! # DeriveTransport::Transport::Project::ExtensionAPI::Policy: the typed VSCodeAPI member classification policy
//!
//! ## Contract
//!
//! - `Rows`: one typed classification row per `VSCodeAPI/<namespace>/<member>`
//!   surface that has no manual Mountain tile: `Surface`, the effective
//!   `Provider` (`Discard` or `Passthrough`) and the closed typed `Reason`.
//! - `Native` and `Relay` rows are never authored here: `ExtensionAPI::Rows`
//!   derives them from the Mountain manual-tile contracts (`Contract/SURFACE.rs`,
//!   `Contract/TILE.rs`, `Contract/EVIDENCE.rs` and the `Effect/Resolve.rs` or
//!   `Effect/Relay.rs` handler source).
//! - `Reasons`: the closed disabled/unsupported reason vocabulary. `Discard`
//!   rows carry `StockExtHost:*` because the stock extension host owns the member
//!   in-process (events, registrations, factories and plain members); the one
//!   explicit `Passthrough` row (`VSCodeAPI/env/openExternal`) carries the
//!   `HostBoundary:OpenExternal` reason so the gap register reports it.
//! - `Validate`: checks the provider vocabulary, the reason vocabulary and the
//!   surface-name order and uniqueness; `ExtensionAPI::Rows` calls it before any
//!   member is classified and refuses a malformed policy row.
//! - `Path`: the authored policy path named by provenance and evidence rows.
//!
//! ## Limits
//!
//! - Authored classification policy only; no member is added to the classified
//!   set here. An unclassified member is refused by `ExtensionAPI::Rows`, never
//!   defaulted to `Passthrough`.
//!
//! Because: a silent `Passthrough` default leaves every unclassified API member
//! with an unknown effective provider and no typed disabled reason.

/// Provider of a member served by a manual Mountain tile with a `Resolve` effect.
pub const ProviderNative:&str = "Native";

/// Provider of a member served by a manual Mountain tile with a `Relay` effect.
pub const ProviderRelay:&str = "Relay";

/// Provider of a member the stock extension host owns without a Land tile.
pub const ProviderDiscard:&str = "Discard";

/// Provider of a member that falls through to the generic host passthrough.
pub const ProviderPassthrough:&str = "Passthrough";

/// Reason of a stock extension host event member.
pub const ReasonEvent:&str = "StockExtHost:Event";

/// Reason of a stock extension host registration member.
pub const ReasonRegistration:&str = "StockExtHost:Registration";

/// Reason of a stock extension host factory member.
pub const ReasonFactory:&str = "StockExtHost:Factory";

/// Reason of a stock extension host plain member.
pub const ReasonMember:&str = "StockExtHost:Member";

/// Reason of the explicit host-boundary passthrough member.
pub const ReasonOpenExternal:&str = "HostBoundary:OpenExternal";

/// The closed disabled/unsupported reason vocabulary.
pub const Reasons:&[&str] = &[
	ReasonEvent,
	ReasonRegistration,
	ReasonFactory,
	ReasonMember,
	ReasonOpenExternal,
];

/// The authored classification policy path.
pub const Path:&str =
	"Element/Maintain/DeriveTransport/Source/Transport/Project/ExtensionAPI/Policy.rs";

/// One typed VSCodeAPI member classification row.
#[derive(Clone, Copy)]
pub struct RuleRow {
	/// Exact `VSCodeAPI/<namespace>/<member>` surface.
	pub Surface:&'static str,

	/// Effective provider (`Discard` or `Passthrough`).
	pub Provider:&'static str,

	/// Typed disabled/unsupported reason.
	pub Reason:&'static str,
}

/// Authored classification rows for every VSCodeAPI member without a manual tile, sorted by `Surface`.
pub const Rows:&[RuleRow] = &[
	RuleRow {
		Surface:"VSCodeAPI/authentication/onDidChangeSessions",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/authentication/registerAuthenticationProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/chat/createChatParticipant",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/commands/registerCommand",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/commands/registerTextEditorCommand",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/comments/createCommentController",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/activeDebugConsole",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/activeDebugSession",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/activeStackItem",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/addBreakpoints",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/asDebugSourceUri",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidChangeActiveDebugSession",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidChangeActiveStackItem",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidChangeBreakpoints",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidReceiveDebugSessionCustomEvent",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidStartDebugSession",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/onDidTerminateDebugSession",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/registerDebugAdapterDescriptorFactory",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/registerDebugAdapterTrackerFactory",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/registerDebugConfigurationProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/removeBreakpoints",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/startDebugging",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/debug/stopDebugging",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/clipboard",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/createTelemetryLogger",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/isTelemetryEnabled",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/onDidChangeLogLevel",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/onDidChangeShell",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/onDidChangeTelemetryEnabled",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/env/openExternal",

		Provider:Provider_Passthrough,

		Reason:ReasonOpenExternal,
	},

	RuleRow {
		Surface:"VSCodeAPI/extensions/getExtension",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/extensions/onDidChange",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/l10n/bundle",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/l10n/t",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/l10n/uri",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/createDiagnosticCollection",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/createLanguageStatusItem",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/getDiagnostics",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/getLanguages",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/match",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/onDidChangeDiagnostics",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerCallHierarchyProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerCodeActionsProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerCodeLensProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerColorProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerCompletionItemProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDeclarationProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDefinitionProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentDropEditProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentFormattingEditProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentHighlightProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentLinkProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentPasteEditProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentSemanticTokensProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerDocumentSymbolProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerEvaluatableExpressionProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerFoldingRangeProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerHoverProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerImplementationProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerInlayHintsProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerInlineCompletionItemProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerInlineValuesProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerLinkedEditingRangeProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerOnTypeFormattingEditProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerReferenceProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerRenameProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerSelectionRangeProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerSignatureHelpProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerTypeDefinitionProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerTypeHierarchyProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/languages/registerWorkspaceSymbolProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/invokeTool",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/onDidChangeChatModels",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/registerLanguageModelChatProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/registerMcpServerDefinitionProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/registerTool",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/selectChatModels",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/lm/tools",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/notebooks/createNotebookController",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/notebooks/createRendererMessaging",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/notebooks/registerNotebookCellStatusBarItemProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/scm/inputBox",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/executeTask",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/fetchTasks",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/onDidEndTask",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/onDidEndTaskProcess",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/onDidStartTask",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/onDidStartTaskProcess",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/tasks/registerTaskProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/tests/createTestController",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/activeColorTheme",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/activeNotebookEditor",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/activeTerminal",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/activeTextEditor",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/createInputBox",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/createQuickPick",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/createStatusBarItem",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/createTerminal",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/createTextEditorDecorationType",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeActiveColorTheme",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeActiveNotebookEditor",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeActiveTerminal",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeActiveTextEditor",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeNotebookEditorSelection",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeNotebookEditorVisibleRanges",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTerminalShellIntegration",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTerminalState",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTextEditorOptions",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTextEditorSelection",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTextEditorViewColumn",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeTextEditorVisibleRanges",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeVisibleNotebookEditors",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeVisibleTextEditors",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidChangeWindowState",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidCloseTerminal",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidEndTerminalShellExecution",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidOpenTerminal",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/onDidStartTerminalShellExecution",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerCustomEditorProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerFileDecorationProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerTerminalLinkProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerTerminalProfileProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerTreeDataProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerUriHandler",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerWebviewPanelSerializer",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/registerWebviewViewProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/setStatusBarMessage",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/state",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/tabGroups",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/terminals",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/visibleNotebookEditors",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/visibleTextEditors",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/window/withScmProgress",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/asRelativePath",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/createFileSystemWatcher",

		Provider:Provider_Discard,

		Reason:ReasonFactory,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/decode",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/encode",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/fs",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/getWorkspaceFolder",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/isAgentManaged",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/notebookDocuments",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidChangeConfiguration",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidChangeNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidChangeTextDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidChangeWorkspaceFolders",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidCloseNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidCloseTextDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidCreateFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidDeleteFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidGrantWorkspaceTrust",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidOpenNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidOpenTextDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidRenameFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidSaveNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onDidSaveTextDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onWillCreateFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onWillDeleteFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onWillRenameFiles",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onWillSaveNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/onWillSaveTextDocument",

		Provider:Provider_Discard,

		Reason:ReasonEvent,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/openNotebookDocument",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerFileSystemProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerNotebookSerializer",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerTaskProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerTextDocumentContentProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerTimelineProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/registerWorkspaceTimelineProvider",

		Provider:Provider_Discard,

		Reason:ReasonRegistration,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/saveAs",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

	RuleRow {
		Surface:"VSCodeAPI/workspace/textDocuments",

		Provider:Provider_Discard,

		Reason:ReasonMember,
	},

];

/// Validates every policy row: VSCodeAPI surface form, provider vocabulary, reason vocabulary, sorted uniqueness.
pub fn Validate() -> Result<(), String> {
	let mut Previous:Option<&'static str> = None;

	for Row in Rows {
		if !Row.Surface.starts_with("VSCodeAPI/") || Row.Surface.split('/').count() != 3 {
			return Err(format!(
				"extension-api policy: `{}` is not a `VSCodeAPI/<namespace>/<member>` surface",
				Row.Surface
			));
		}

		if Row.Provider != ProviderDiscard && Row.Provider != ProviderPassthrough {
			return Err(format!(
				"extension-api policy: `{}` has provider `{}`; Native and Relay are derived from manual tiles only",
				Row.Surface,
				Row.Provider
			));
		}

		if !Reasons.contains(&Row.Reason) {
			return Err(format!(
				"extension-api policy: `{}` has unknown reason `{}`",
				Row.Surface,
				Row.Reason
			));
		}

		if let Some(Earlier) = Previous {
			if Earlier >= Row.Surface {
				return Err(format!(
					"extension-api policy: `{}` is duplicated or out of order after `{Earlier}`",
					Row.Surface
				));
			}
		}

		Previous = Some(Row.Surface);
	}

	Ok(())
}

#[cfg(test)]
#[path = "Policy/Tests.rs"]
mod Tests;
