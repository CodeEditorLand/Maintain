//! # Codegen::Generator::Surface::Policy: the typed surface policy
//!
//! ## Contract
//!
//! - `Type`: the one typed policy value `Maintain.Codegen.Surface` reads: the
//!   default provider, match, state and tile prefix, the override state, the
//!   Node builtin surfaces, the recorded parity shortcuts (provider `Native`
//!   promotion plus the `NATIVE` handler rows) and the authored override rows.
//! - `OverrideRow`: one authored override row (`Surface`, `Tile`, `Match`,
//!   `Provider`, `State`); an empty field inherits the generated row value.
//! - `ShortcutRow` / `ShortcutEntry`: one recorded parity shortcut (`Surface`,
//!   `Kind`, `Entries`) with its `(Args, Result)` replay samples.
//! - `Authored`: the single typed policy value; it is hashed into the derived-row
//!   source digest.
//! - `Path`: the authored policy path named by provenance and registry rows.
//!
//! ## Limits
//!
//! - Policy only; row derivation and validation live in
//!   `Codegen::Generator::Surface::Rows`.

/// One authored override row.
pub struct OverrideRow {
	/// Exact surface name.
	pub Surface:&'static str,

	/// Tile id; empty inherits the generated row tile.
	pub Tile:&'static str,

	/// Match kind; empty inherits the generated row match.
	pub Match:&'static str,

	/// Provider (`Native`, `Relay`, `Discard` or `Passthrough`); empty inherits
	/// the generated row provider.
	pub Provider:&'static str,

	/// Emission state (`Override`); empty defaults to the policy override state.
	pub State:&'static str,
}

/// One recorded parity shortcut entry.
pub struct ShortcutEntry {
	/// Recorded call arguments sample.
	pub Args:&'static str,

	/// Recorded call result sample.
	pub Result:&'static str,
}

/// One recorded parity shortcut row.
pub struct ShortcutRow {
	/// Exact surface name.
	pub Surface:&'static str,

	/// Handler kind (`pure`, `grammar`, `handler` or `default`).
	pub Kind:&'static str,

	/// Recorded `(Args, Result)` replay samples.
	pub Entries:&'static [ShortcutEntry],
}

/// The typed surface policy value.
pub struct Type {
	/// Provider for a generated row without a shortcut promotion.
	pub DefaultProvider:&'static str,

	/// Match kind for every generated row.
	pub DefaultMatch:&'static str,

	/// State for every generated row.
	pub DefaultState:&'static str,

	/// State for every authored override row.
	pub OverrideState:&'static str,

	/// Tile-id prefix (`<TilePrefix>/<Surface>`).
	pub TilePrefix:&'static str,

	/// Node builtin surfaces (`Node/<builtin>`).
	pub NodeBuiltins:&'static [&'static str],

	/// Recorded parity shortcuts that promote a generated row to `Native` and
	/// supply the `NATIVE` handler rows.
	pub Shortcuts:&'static [ShortcutRow],

	/// Authored override rows emitted into the override surface table.
	pub Overrides:&'static [OverrideRow],
}

/// The authored surface policy path.
pub const Path:&str =
	"Element/Maintain/Codegen/Source/Generator/Surface/Policy.rs";

/// The one typed surface policy `Maintain.Codegen.Surface` reads.
pub const Authored:Type = Type {
	DefaultProvider:"Passthrough",

	DefaultMatch:"exact",

	DefaultState:"ProductTile",

	OverrideState:"Override",

	TilePrefix:"Mountain",

	NodeBuiltins:&["fs", "os", "crypto", "child_process", "net", "http", "worker_threads"],

	Shortcuts:&[
		ShortcutRow {
			Surface:"VSCodeAPI/debug/addBreakpoints",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[[]]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/registerDebugAdapterDescriptorFactory",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",null]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/registerDebugAdapterTrackerFactory",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",null]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/registerDebugConfigurationProvider",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",{}]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/removeBreakpoints",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[[]]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/startDebugging",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[null,\"water\"]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/debug/stopDebugging",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/extensions/getExtension",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\"]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/l10n/t",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\"]",

					Result:"water",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/languages/createDiagnosticCollection",

			Kind:"grammar",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"{\"_name\":\"_generated_diagnostic_collection_name_#0\",\"_owner\":\"_generated_diagnostic_collection_name_#0\",\"_maxDiagnosticsTotal\":1100,\"_maxDiagnosticsPerFile\":1000,\"_isDisposed\":false}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/languages/getDiagnostics",

			Kind:"grammar",

			Entries:&[
				ShortcutEntry {
					Args:"[{\"$mid\":1,\"external\":\"file:///tmp/water-probe\",\"path\":\"/tmp/water-probe\",\"scheme\":\"file\"}]",

					Result:"[]",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/languages/getLanguages",

			Kind:"grammar",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"[]",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/tasks/executeTask",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[null]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/tasks/fetchTasks",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/tasks/registerTaskProvider",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",{}]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/tests/createTestController",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",\"water\"]",

					Result:"{\"items\":[],\"label\":\"water\",\"id\":\"water\"}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/createInputBox",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"{\"_store\":{\"_toDispose\":{},\"_isDisposed\":false},\"_extension\":{\"activationEvents\":[\"*\"],\"contributes\":{\"commands\":[{\"command\":\"waterProbe.fuzz\",\"title\":\"Water Probe: Fuzz surfaces\"},{\"command\":\"waterProbe.find\",\"title\":\"Water Probe: Fuzzy find surfaces\"},{\"command\":\"waterProbe.ui\",\"title\":\"Water Probe: Drive UI surfaces\"},{\"command\":\"waterProbe.call.registerCodeActionsProvider\",\"title\":\"Water Probe: Call registerCodeActionsProvider\"},{\"command\":\"waterProbe.call.registerDocumentPasteEditProvider\",\"title\":\"Wat",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/createQuickPick",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"{\"_store\":{\"_toDispose\":{},\"_isDisposed\":false},\"_extension\":{\"activationEvents\":[\"*\"],\"contributes\":{\"commands\":[{\"command\":\"waterProbe.fuzz\",\"title\":\"Water Probe: Fuzz surfaces\"},{\"command\":\"waterProbe.find\",\"title\":\"Water Probe: Fuzzy find surfaces\"},{\"command\":\"waterProbe.ui\",\"title\":\"Water Probe: Drive UI surfaces\"},{\"command\":\"waterProbe.call.registerCodeActionsProvider\",\"title\":\"Water Probe: Call registerCodeActionsProvider\"},{\"command\":\"waterProbe.call.registerDocumentPasteEditProvider\",\"title\":\"Wat",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/createStatusBarItem",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\"]",

					Result:"{\"_disposed\":false,\"_text\":\"\",\"_latestCommandRegistrationWasPublished\":false,\"_staleCommandRegistrations\":{\"_toDispose\":{},\"_isDisposed\":false},\"_entryId\":\"water.water-probe.water\",\"_extension\":{\"activationEvents\":[\"*\"],\"contributes\":{\"commands\":[{\"command\":\"waterProbe.fuzz\",\"title\":\"Water Probe: Fuzz surfaces\"},{\"command\":\"waterProbe.find\",\"title\":\"Water Probe: Fuzzy find surfaces\"},{\"command\":\"waterProbe.ui\",\"title\":\"Water Probe: Drive UI surfaces\"},{\"command\":\"waterProbe.call.registerCodeActionsProvider\"",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/createTerminal",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"{\"name\":\"\",\"processId\":{},\"creationOptions\":{},\"state\":{\"isInteractedWith\":false}}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/createTextEditorDecorationType",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[{}]",

					Result:"{\"key\":\"TextEditorDecorationType1\"}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/registerTerminalLinkProvider",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[{}]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/registerTerminalProfileProvider",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",{}]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/window/setStatusBarMessage",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",0]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/workspace/asRelativePath",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\"]",

					Result:"water",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/workspace/getConfiguration",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[]",

					Result:"{}",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/workspace/getWorkspaceFolder",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[{\"$mid\":1,\"path\":\"/tmp/water-probe\",\"scheme\":\"file\"}]",

					Result:"null",
				},
			],
		},
		ShortcutRow {
			Surface:"VSCodeAPI/workspace/registerTaskProvider",

			Kind:"pure",

			Entries:&[
				ShortcutEntry {
					Args:"[\"water\",{}]",

					Result:"{}",
				},
			],
		},
	],

	Overrides:&[
		OverrideRow {
			Surface:"VSCodeAPI/authentication/getAccounts",

			Tile:"Mountain/VSCodeAPI/authentication/getAccounts",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/authentication/getSession",

			Tile:"Mountain/VSCodeAPI/authentication/getSession",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/authentication/onDidChangeSessions",

			Tile:"Mountain/VSCodeAPI/authentication/onDidChangeSessions",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/authentication/registerAuthenticationProvider",

			Tile:"Mountain/VSCodeAPI/authentication/registerAuthenticationProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/chat/createChatParticipant",

			Tile:"Mountain/VSCodeAPI/chat/createChatParticipant",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/commands/executeCommand",

			Tile:"Mountain/VSCodeAPI/commands/executeCommand",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/commands/getCommands",

			Tile:"Mountain/VSCodeAPI/commands/getCommands",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/commands/registerCommand",

			Tile:"Mountain/VSCodeAPI/commands/registerCommand",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/commands/registerTextEditorCommand",

			Tile:"Mountain/VSCodeAPI/commands/registerTextEditorCommand",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/comments/createCommentController",

			Tile:"Mountain/VSCodeAPI/comments/createCommentController",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/activeDebugConsole",

			Tile:"Mountain/VSCodeAPI/debug/activeDebugConsole",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/activeDebugSession",

			Tile:"Mountain/VSCodeAPI/debug/activeDebugSession",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/activeStackItem",

			Tile:"Mountain/VSCodeAPI/debug/activeStackItem",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/asDebugSourceUri",

			Tile:"Mountain/VSCodeAPI/debug/asDebugSourceUri",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/breakpoints",

			Tile:"Mountain/VSCodeAPI/debug/breakpoints",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidChangeActiveDebugSession",

			Tile:"Mountain/VSCodeAPI/debug/onDidChangeActiveDebugSession",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidChangeActiveStackItem",

			Tile:"Mountain/VSCodeAPI/debug/onDidChangeActiveStackItem",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidChangeBreakpoints",

			Tile:"Mountain/VSCodeAPI/debug/onDidChangeBreakpoints",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidReceiveDebugSessionCustomEvent",

			Tile:"Mountain/VSCodeAPI/debug/onDidReceiveDebugSessionCustomEvent",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidStartDebugSession",

			Tile:"Mountain/VSCodeAPI/debug/onDidStartDebugSession",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/debug/onDidTerminateDebugSession",

			Tile:"Mountain/VSCodeAPI/debug/onDidTerminateDebugSession",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/appHost",

			Tile:"Mountain/VSCodeAPI/env/appHost",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/appName",

			Tile:"Mountain/VSCodeAPI/env/appName",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/appRoot",

			Tile:"Mountain/VSCodeAPI/env/appRoot",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/asExternalUri",

			Tile:"Mountain/VSCodeAPI/env/asExternalUri",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/clipboard",

			Tile:"Mountain/VSCodeAPI/env/clipboard",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/createTelemetryLogger",

			Tile:"Mountain/VSCodeAPI/env/createTelemetryLogger",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/isAppPortable",

			Tile:"Mountain/VSCodeAPI/env/isAppPortable",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/isNewAppInstall",

			Tile:"Mountain/VSCodeAPI/env/isNewAppInstall",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/isTelemetryEnabled",

			Tile:"Mountain/VSCodeAPI/env/isTelemetryEnabled",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/language",

			Tile:"Mountain/VSCodeAPI/env/language",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/logLevel",

			Tile:"Mountain/VSCodeAPI/env/logLevel",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/machineId",

			Tile:"Mountain/VSCodeAPI/env/machineId",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/onDidChangeLogLevel",

			Tile:"Mountain/VSCodeAPI/env/onDidChangeLogLevel",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/onDidChangeShell",

			Tile:"Mountain/VSCodeAPI/env/onDidChangeShell",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/onDidChangeTelemetryEnabled",

			Tile:"Mountain/VSCodeAPI/env/onDidChangeTelemetryEnabled",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/remoteName",

			Tile:"Mountain/VSCodeAPI/env/remoteName",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/sessionId",

			Tile:"Mountain/VSCodeAPI/env/sessionId",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/shell",

			Tile:"Mountain/VSCodeAPI/env/shell",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/uiKind",

			Tile:"Mountain/VSCodeAPI/env/uiKind",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/env/uriScheme",

			Tile:"Mountain/VSCodeAPI/env/uriScheme",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/extensions/all",

			Tile:"Mountain/VSCodeAPI/extensions/all",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/extensions/onDidChange",

			Tile:"Mountain/VSCodeAPI/extensions/onDidChange",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/l10n/bundle",

			Tile:"Mountain/VSCodeAPI/l10n/bundle",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/l10n/uri",

			Tile:"Mountain/VSCodeAPI/l10n/uri",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/createLanguageStatusItem",

			Tile:"Mountain/VSCodeAPI/languages/createLanguageStatusItem",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/match",

			Tile:"Mountain/VSCodeAPI/languages/match",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/onDidChangeDiagnostics",

			Tile:"Mountain/VSCodeAPI/languages/onDidChangeDiagnostics",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerCallHierarchyProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerCallHierarchyProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerCodeActionsProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerCodeActionsProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerCodeLensProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerCodeLensProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerColorProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerColorProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerCompletionItemProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerCompletionItemProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDeclarationProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDeclarationProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDefinitionProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDefinitionProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentDropEditProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentDropEditProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentFormattingEditProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentFormattingEditProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentHighlightProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentHighlightProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentLinkProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentLinkProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentPasteEditProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentPasteEditProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentRangeSemanticTokensProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentSemanticTokensProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentSemanticTokensProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerDocumentSymbolProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerDocumentSymbolProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerEvaluatableExpressionProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerEvaluatableExpressionProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerFoldingRangeProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerFoldingRangeProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerHoverProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerHoverProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerImplementationProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerImplementationProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerInlayHintsProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerInlayHintsProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerInlineCompletionItemProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerInlineCompletionItemProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerInlineValuesProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerInlineValuesProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerLinkedEditingRangeProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerLinkedEditingRangeProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerMultiDocumentHighlightProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerMultiDocumentHighlightProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerNewSymbolNamesProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerNewSymbolNamesProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerOnTypeFormattingEditProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerOnTypeFormattingEditProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerReferenceProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerReferenceProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerRenameProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerRenameProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerSelectionRangeProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerSelectionRangeProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerSignatureHelpProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerSignatureHelpProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerStructuralDiffProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerStructuralDiffProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerTypeDefinitionProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerTypeDefinitionProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerTypeHierarchyProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerTypeHierarchyProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/registerWorkspaceSymbolProvider",

			Tile:"Mountain/VSCodeAPI/languages/registerWorkspaceSymbolProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/setLanguageConfiguration",

			Tile:"Mountain/VSCodeAPI/languages/setLanguageConfiguration",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/languages/setTextDocumentLanguage",

			Tile:"Mountain/VSCodeAPI/languages/setTextDocumentLanguage",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/invokeTool",

			Tile:"Mountain/VSCodeAPI/lm/invokeTool",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/onDidChangeChatModels",

			Tile:"Mountain/VSCodeAPI/lm/onDidChangeChatModels",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/registerLanguageModelChatProvider",

			Tile:"Mountain/VSCodeAPI/lm/registerLanguageModelChatProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/registerMcpServerDefinitionProvider",

			Tile:"Mountain/VSCodeAPI/lm/registerMcpServerDefinitionProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/registerTool",

			Tile:"Mountain/VSCodeAPI/lm/registerTool",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/selectChatModels",

			Tile:"Mountain/VSCodeAPI/lm/selectChatModels",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/lm/tools",

			Tile:"Mountain/VSCodeAPI/lm/tools",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/notebooks/createNotebookController",

			Tile:"Mountain/VSCodeAPI/notebooks/createNotebookController",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/notebooks/createRendererMessaging",

			Tile:"Mountain/VSCodeAPI/notebooks/createRendererMessaging",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/notebooks/registerNotebookCellStatusBarItemProvider",

			Tile:"Mountain/VSCodeAPI/notebooks/registerNotebookCellStatusBarItemProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/scm/createSourceControl",

			Tile:"Mountain/VSCodeAPI/scm/createSourceControl",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/scm/inputBox",

			Tile:"Mountain/VSCodeAPI/scm/inputBox",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/tasks/onDidEndTask",

			Tile:"Mountain/VSCodeAPI/tasks/onDidEndTask",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/tasks/onDidEndTaskProcess",

			Tile:"Mountain/VSCodeAPI/tasks/onDidEndTaskProcess",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/tasks/onDidStartTask",

			Tile:"Mountain/VSCodeAPI/tasks/onDidStartTask",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/tasks/onDidStartTaskProcess",

			Tile:"Mountain/VSCodeAPI/tasks/onDidStartTaskProcess",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/tasks/taskExecutions",

			Tile:"Mountain/VSCodeAPI/tasks/taskExecutions",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/activeColorTheme",

			Tile:"Mountain/VSCodeAPI/window/activeColorTheme",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/activeNotebookEditor",

			Tile:"Mountain/VSCodeAPI/window/activeNotebookEditor",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/activeTerminal",

			Tile:"Mountain/VSCodeAPI/window/activeTerminal",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/activeTextEditor",

			Tile:"Mountain/VSCodeAPI/window/activeTextEditor",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/createOutputChannel",

			Tile:"Mountain/VSCodeAPI/window/createOutputChannel",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/createTreeView",

			Tile:"Mountain/VSCodeAPI/window/createTreeView",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/createWebviewPanel",

			Tile:"Mountain/VSCodeAPI/window/createWebviewPanel",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeActiveColorTheme",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeActiveColorTheme",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeActiveNotebookEditor",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeActiveNotebookEditor",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeActiveTerminal",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeActiveTerminal",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeActiveTextEditor",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeActiveTextEditor",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeNotebookEditorSelection",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeNotebookEditorSelection",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeNotebookEditorVisibleRanges",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeNotebookEditorVisibleRanges",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTerminalShellIntegration",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTerminalShellIntegration",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTerminalState",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTerminalState",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTextEditorOptions",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTextEditorOptions",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTextEditorSelection",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTextEditorSelection",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTextEditorViewColumn",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTextEditorViewColumn",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeTextEditorVisibleRanges",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeTextEditorVisibleRanges",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeVisibleNotebookEditors",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeVisibleNotebookEditors",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeVisibleTextEditors",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeVisibleTextEditors",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidChangeWindowState",

			Tile:"Mountain/VSCodeAPI/window/onDidChangeWindowState",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidCloseTerminal",

			Tile:"Mountain/VSCodeAPI/window/onDidCloseTerminal",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidEndTerminalShellExecution",

			Tile:"Mountain/VSCodeAPI/window/onDidEndTerminalShellExecution",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidOpenTerminal",

			Tile:"Mountain/VSCodeAPI/window/onDidOpenTerminal",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/onDidStartTerminalShellExecution",

			Tile:"Mountain/VSCodeAPI/window/onDidStartTerminalShellExecution",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerCustomEditorProvider",

			Tile:"Mountain/VSCodeAPI/window/registerCustomEditorProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerFileDecorationProvider",

			Tile:"Mountain/VSCodeAPI/window/registerFileDecorationProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerTreeDataProvider",

			Tile:"Mountain/VSCodeAPI/window/registerTreeDataProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerUriHandler",

			Tile:"Mountain/VSCodeAPI/window/registerUriHandler",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerWebviewPanelSerializer",

			Tile:"Mountain/VSCodeAPI/window/registerWebviewPanelSerializer",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/registerWebviewViewProvider",

			Tile:"Mountain/VSCodeAPI/window/registerWebviewViewProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showErrorMessage",

			Tile:"Mountain/VSCodeAPI/window/showErrorMessage",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showInformationMessage",

			Tile:"Mountain/VSCodeAPI/window/showInformationMessage",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showInputBox",

			Tile:"Mountain/VSCodeAPI/window/showInputBox",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showNotebookDocument",

			Tile:"Mountain/VSCodeAPI/window/showNotebookDocument",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showOpenDialog",

			Tile:"Mountain/VSCodeAPI/window/showOpenDialog",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showQuickPick",

			Tile:"Mountain/VSCodeAPI/window/showQuickPick",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showSaveDialog",

			Tile:"Mountain/VSCodeAPI/window/showSaveDialog",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showTextDocument",

			Tile:"Mountain/VSCodeAPI/window/showTextDocument",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showWarningMessage",

			Tile:"Mountain/VSCodeAPI/window/showWarningMessage",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/showWorkspaceFolderPick",

			Tile:"Mountain/VSCodeAPI/window/showWorkspaceFolderPick",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/state",

			Tile:"Mountain/VSCodeAPI/window/state",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/tabGroups",

			Tile:"Mountain/VSCodeAPI/window/tabGroups",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/terminals",

			Tile:"Mountain/VSCodeAPI/window/terminals",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/visibleNotebookEditors",

			Tile:"Mountain/VSCodeAPI/window/visibleNotebookEditors",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/visibleTextEditors",

			Tile:"Mountain/VSCodeAPI/window/visibleTextEditors",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/withProgress",

			Tile:"Mountain/VSCodeAPI/window/withProgress",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/window/withScmProgress",

			Tile:"Mountain/VSCodeAPI/window/withScmProgress",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/applyEdit",

			Tile:"Mountain/VSCodeAPI/workspace/applyEdit",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/createFileSystemWatcher",

			Tile:"Mountain/VSCodeAPI/workspace/createFileSystemWatcher",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/decode",

			Tile:"Mountain/VSCodeAPI/workspace/decode",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/encode",

			Tile:"Mountain/VSCodeAPI/workspace/encode",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/findFiles",

			Tile:"Mountain/VSCodeAPI/workspace/findFiles",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/fs",

			Tile:"Mountain/VSCodeAPI/workspace/fs",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/isAgentManaged",

			Tile:"Mountain/VSCodeAPI/workspace/isAgentManaged",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/isTrusted",

			Tile:"Mountain/VSCodeAPI/workspace/isTrusted",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/name",

			Tile:"Mountain/VSCodeAPI/workspace/name",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/notebookDocuments",

			Tile:"Mountain/VSCodeAPI/workspace/notebookDocuments",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidChangeConfiguration",

			Tile:"Mountain/VSCodeAPI/workspace/onDidChangeConfiguration",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidChangeNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidChangeNotebookDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidChangeTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidChangeTextDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidChangeWorkspaceFolders",

			Tile:"Mountain/VSCodeAPI/workspace/onDidChangeWorkspaceFolders",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidCloseNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidCloseNotebookDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidCloseTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidCloseTextDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidCreateFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onDidCreateFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidDeleteFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onDidDeleteFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidGrantWorkspaceTrust",

			Tile:"Mountain/VSCodeAPI/workspace/onDidGrantWorkspaceTrust",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidOpenNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidOpenNotebookDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidOpenTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidOpenTextDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidRenameFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onDidRenameFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidSaveNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidSaveNotebookDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onDidSaveTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onDidSaveTextDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onWillCreateFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onWillCreateFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onWillDeleteFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onWillDeleteFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onWillRenameFiles",

			Tile:"Mountain/VSCodeAPI/workspace/onWillRenameFiles",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onWillSaveNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onWillSaveNotebookDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/onWillSaveTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/onWillSaveTextDocument",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/openNotebookDocument",

			Tile:"Mountain/VSCodeAPI/workspace/openNotebookDocument",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/openTextDocument",

			Tile:"Mountain/VSCodeAPI/workspace/openTextDocument",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/registerFileSystemProvider",

			Tile:"Mountain/VSCodeAPI/workspace/registerFileSystemProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/registerNotebookSerializer",

			Tile:"Mountain/VSCodeAPI/workspace/registerNotebookSerializer",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/registerTextDocumentContentProvider",

			Tile:"Mountain/VSCodeAPI/workspace/registerTextDocumentContentProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/registerTimelineProvider",

			Tile:"Mountain/VSCodeAPI/workspace/registerTimelineProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/registerWorkspaceTimelineProvider",

			Tile:"Mountain/VSCodeAPI/workspace/registerWorkspaceTimelineProvider",

			Match:"exact",

			Provider:"Discard",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/rootPath",

			Tile:"Mountain/VSCodeAPI/workspace/rootPath",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/save",

			Tile:"Mountain/VSCodeAPI/workspace/save",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/saveAll",

			Tile:"Mountain/VSCodeAPI/workspace/saveAll",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/saveAs",

			Tile:"Mountain/VSCodeAPI/workspace/saveAs",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/textDocuments",

			Tile:"Mountain/VSCodeAPI/workspace/textDocuments",

			Match:"exact",

			Provider:"Relay",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/updateWorkspaceFolders",

			Tile:"Mountain/VSCodeAPI/workspace/updateWorkspaceFolders",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/workspaceFile",

			Tile:"Mountain/VSCodeAPI/workspace/workspaceFile",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
		OverrideRow {
			Surface:"VSCodeAPI/workspace/workspaceFolders",

			Tile:"Mountain/VSCodeAPI/workspace/workspaceFolders",

			Match:"exact",

			Provider:"Native",

			State:"Override",
		},
	],
};
