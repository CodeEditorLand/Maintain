//! # DeriveTransport::Transport::Project::ExtensionAPI::Policy: the typed VSCodeAPI member classification policy
//!
//! ## Contract
//!
//! - `Rows`: one typed classification row per `VSCodeAPI/<namespace>/<member>`
//!   surface that has no manual Mountain tile: `Surface`, the effective
//!   `Provider` (`Discard` or `Passthrough`) and the closed typed `Reason`.
//! - `Native` and `Relay` rows are never authored here: `ExtensionAPI::Rows`
//!   derives them from the Mountain manual-tile contracts
//!   (`Contract/SURFACE.rs`, `Contract/TILE.rs`, `Contract/EVIDENCE.rs` and the
//!   `Effect/Resolve.rs` or `Effect/Relay.rs` handler source).
//! - `Reasons`: the closed disabled/unsupported reason vocabulary. `Discard`
//!   rows carry `StockExtHost:*` because the stock extension host owns the
//!   member in-process (events, registrations, factories and plain members);
//!   the one explicit `Passthrough` row (`VSCodeAPI/env/openExternal`) carries
//!   the `HostBoundary:OpenExternal` reason so the gap register reports it.
//! - `Validate`: checks the provider vocabulary, the reason vocabulary and the
//!   surface-name order and uniqueness; `ExtensionAPI::Rows` calls it before
//!   any member is classified and refuses a malformed policy row.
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

/// Provider of a member served by a manual Mountain tile with a `Resolve`
/// effect.
pub const ProviderNative: &str = "Native";

/// Provider of a member served by a manual Mountain tile with a `Relay` effect.
pub const ProviderRelay: &str = "Relay";

/// Provider of a member the stock extension host owns without a Land tile.
pub const ProviderDiscard: &str = "Discard";

/// Provider of a member that falls through to the generic host passthrough.
pub const ProviderPassthrough: &str = "Passthrough";

/// Reason of a stock extension host event member.
pub const ReasonEvent: &str = "StockExtHost:Event";

/// Reason of a stock extension host registration member.
pub const ReasonRegistration: &str = "StockExtHost:Registration";

/// Reason of a stock extension host factory member.
pub const ReasonFactory: &str = "StockExtHost:Factory";

/// Reason of a stock extension host plain member.
pub const ReasonMember: &str = "StockExtHost:Member";

/// Reason of the explicit host-boundary passthrough member.
pub const ReasonOpenExternal: &str = "HostBoundary:OpenExternal";

/// The closed disabled/unsupported reason vocabulary.
pub const Reasons: &[&str] = &[
	ReasonEvent,
	ReasonRegistration,
	ReasonFactory,
	ReasonMember,
	ReasonOpenExternal,
];

/// The authored classification policy path.
pub const Path: &str = "Element/Maintain/DeriveTransport/Source/Transport/Project/ExtensionAPI/Policy.rs";

/// One typed VSCodeAPI member classification row.
#[derive(Clone, Copy)]
pub struct RuleRow {
	/// Exact `VSCodeAPI/<namespace>/<member>` surface.
	pub Surface: &'static str,

	/// Effective provider (`Discard` or `Passthrough`).
	pub Provider: &'static str,

	/// Typed disabled/unsupported reason.
	pub Reason: &'static str,
}

/// Authored classification rows for every VSCodeAPI member without a manual
/// tile, sorted by `Surface`.
pub const Rows: &[RuleRow] = &[
	RuleRow {
		Surface: "VSCodeAPI/authentication/onDidChangeSessions",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/authentication/registerAuthenticationProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/chat/createChatParticipant",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/commands/registerCommand",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/commands/registerTextEditorCommand",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/comments/createCommentController",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/activeDebugConsole",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/activeDebugSession",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/activeStackItem",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/addBreakpoints",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/asDebugSourceUri",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidChangeActiveDebugSession",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidChangeActiveStackItem",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidChangeBreakpoints",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidReceiveDebugSessionCustomEvent",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidStartDebugSession",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/onDidTerminateDebugSession",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/registerDebugAdapterDescriptorFactory",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/registerDebugAdapterTrackerFactory",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/registerDebugConfigurationProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/removeBreakpoints",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/startDebugging",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/debug/stopDebugging",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/clipboard",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/createTelemetryLogger",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/isTelemetryEnabled",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/onDidChangeLogLevel",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/onDidChangeShell",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/onDidChangeTelemetryEnabled",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/env/openExternal",

		Provider: ProviderPassthrough,

		Reason: ReasonOpenExternal,
	},
	RuleRow {
		Surface: "VSCodeAPI/extensions/getExtension",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/extensions/onDidChange",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/l10n/bundle",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/l10n/t",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/l10n/uri",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/createDiagnosticCollection",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/createLanguageStatusItem",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/getDiagnostics",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/getLanguages",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/match",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/onDidChangeDiagnostics",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerCallHierarchyProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerCodeActionsProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerCodeLensProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerColorProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerCompletionItemProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDeclarationProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDefinitionProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentDropEditProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentFormattingEditProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentHighlightProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentLinkProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentPasteEditProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentSemanticTokensProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerDocumentSymbolProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerEvaluatableExpressionProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerFoldingRangeProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerHoverProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerImplementationProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerInlayHintsProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerInlineCompletionItemProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerInlineValuesProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerLinkedEditingRangeProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerOnTypeFormattingEditProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerReferenceProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerRenameProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerSelectionRangeProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerSignatureHelpProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerTypeDefinitionProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerTypeHierarchyProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/languages/registerWorkspaceSymbolProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/invokeTool",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/onDidChangeChatModels",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/registerLanguageModelChatProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/registerMcpServerDefinitionProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/registerTool",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/selectChatModels",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/lm/tools",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/notebooks/createNotebookController",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/notebooks/createRendererMessaging",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/notebooks/registerNotebookCellStatusBarItemProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/scm/inputBox",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/executeTask",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/fetchTasks",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/onDidEndTask",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/onDidEndTaskProcess",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/onDidStartTask",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/onDidStartTaskProcess",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/tasks/registerTaskProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/tests/createTestController",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/activeColorTheme",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/activeNotebookEditor",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/activeTerminal",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/activeTextEditor",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/createInputBox",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/createQuickPick",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/createStatusBarItem",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/createTerminal",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/createTextEditorDecorationType",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeActiveColorTheme",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeActiveNotebookEditor",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeActiveTerminal",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeActiveTextEditor",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeNotebookEditorSelection",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeNotebookEditorVisibleRanges",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTerminalShellIntegration",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTerminalState",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTextEditorOptions",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTextEditorSelection",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTextEditorViewColumn",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeTextEditorVisibleRanges",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeVisibleNotebookEditors",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeVisibleTextEditors",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidChangeWindowState",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidCloseTerminal",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidEndTerminalShellExecution",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidOpenTerminal",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/onDidStartTerminalShellExecution",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerCustomEditorProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerFileDecorationProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerTerminalLinkProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerTerminalProfileProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerTreeDataProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerUriHandler",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerWebviewPanelSerializer",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/registerWebviewViewProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/setStatusBarMessage",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/state",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/tabGroups",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/terminals",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/visibleNotebookEditors",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/visibleTextEditors",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/window/withScmProgress",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/asRelativePath",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/createFileSystemWatcher",

		Provider: ProviderDiscard,

		Reason: ReasonFactory,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/decode",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/encode",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/fs",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/getWorkspaceFolder",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/isAgentManaged",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/notebookDocuments",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidChangeConfiguration",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidChangeNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidChangeTextDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidChangeWorkspaceFolders",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidCloseNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidCloseTextDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidCreateFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidDeleteFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidGrantWorkspaceTrust",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidOpenNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidOpenTextDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidRenameFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidSaveNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onDidSaveTextDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onWillCreateFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onWillDeleteFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onWillRenameFiles",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onWillSaveNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/onWillSaveTextDocument",

		Provider: ProviderDiscard,

		Reason: ReasonEvent,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/openNotebookDocument",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerFileSystemProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerNotebookSerializer",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerTaskProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerTextDocumentContentProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerTimelineProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/registerWorkspaceTimelineProvider",

		Provider: ProviderDiscard,

		Reason: ReasonRegistration,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/saveAs",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
	RuleRow {
		Surface: "VSCodeAPI/workspace/textDocuments",

		Provider: ProviderDiscard,

		Reason: ReasonMember,
	},
];

/// Validates every policy row: VSCodeAPI surface form, provider vocabulary,
/// reason vocabulary, sorted uniqueness.
pub fn Validate() -> Result<(), String> {
	let mut Previous: Option<&'static str> = None;

	for Row in Rows {
		if !Row.Surface.starts_with("VSCodeAPI/")
			|| Row.Surface.split('/').count() != 3
		{
			return Err(format!(
				"extension-api policy: `{}` is not a `VSCodeAPI/<namespace>/<member>` surface",
				Row.Surface
			));
		}

		if Row.Provider != ProviderDiscard
			&& Row.Provider != ProviderPassthrough
		{
			return Err(format!(
				"extension-api policy: `{}` has provider `{}`; Native and Relay are derived from manual tiles only",
				Row.Surface, Row.Provider
			));
		}

		if !Reasons.contains(&Row.Reason) {
			return Err(format!(
				"extension-api policy: `{}` has unknown reason `{}`",
				Row.Surface, Row.Reason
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
