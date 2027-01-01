//! # Derivation::GroveAPIBridge::Policy: the typed Grove APIBridge built-in policy rows
//!
//! ## Contract
//!
//! - `Shape` is the closed built-in method family shared with the generated
//!   Grove rows: `Bridge` (`api.dispose`), `Api` (namespace methods/properties
//!   absent from the upstream surface), `Event` (namespace events absent from
//!   the upstream surface) and `Handle` (per-object handle methods).
//! - `Row` is one typed policy row (`Name`, `Description`, `Shape`); `Rows` is
//!   the one authored policy table and `Validate()` refuses an empty or
//!   duplicate name or an empty description.
//! - `Exclusion` is one declared upstream surface member Grove does not
//!   register (`Name`, `Reason`); `Exclusions` is the one exclusion table and
//!   `Validate()` refuses an empty or duplicate name or an empty reason. Every
//!   other upstream value member derives a row from
//!   `Store::Upstream::VSCodeDTSSurface`.
//! - `MUST` keep every policy row keyed by the exact `BuiltinMethods` dispatch
//!   name; the generated projection appends them after the upstream-derived
//!   rows.
//!
//! ## Limits
//!
//! - Policy only; row derivation, rendering and upstream fact reads stay in
//!   `Derivation::GroveAPIBridge`.

/// One typed Grove APIBridge policy row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
	/// Built-in method name as dispatched by `DispatchBuiltin`.
	pub Name: &'static str,

	/// One-line method description surfaced by `GetMethods`.
	pub Description: &'static str,

	/// Built-in method family.
	pub Shape: super::Shape::Enum,
}

/// One declared upstream surface member Grove does not register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exclusion {
	/// Qualified upstream member name (`namespace.member`).
	pub Name: &'static str,

	/// Why Grove does not register the member.
	pub Reason: &'static str,
}

/// The one authored Grove APIBridge policy row table.
pub const Rows: &[Row] = &[
	Row {
		Name: "api.dispose",

		Description: "Dispose one or more API handles",

		Shape: super::Shape::Enum::Bridge,
	},
	Row {
		Name: "env.isMac",

		Description: "Whether the host OS is macOS",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.isWindows",

		Description: "Whether the host OS is Windows",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.isLinux",

		Description: "Whether the host OS is Linux",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.isPortable",

		Description: "Whether the app is portable",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.isWeb",

		Description: "Whether this is a web host",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.isMobile",

		Description: "Whether this is a mobile host",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.getEnvVar",

		Description: "Read one environment variable",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "env.clipboard.readText",

		Description: "Read the clipboard as text",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "env.clipboard.writeText",

		Description: "Write text to the clipboard",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.readFile",

		Description: "Read a file",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.writeFile",

		Description: "Write a file",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.stat",

		Description: "Stat a file",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.readDirectory",

		Description: "List a directory",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.createDirectory",

		Description: "Create a directory",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.delete",

		Description: "Delete a file or directory",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.rename",

		Description: "Rename a file or directory",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "workspace.fs.copy",

		Description: "Copy a file or directory",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.progress.report",

		Description: "Report progress for a progress handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.progress.end",

		Description: "End a progress handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.append",

		Description: "Append text to an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.appendLine",

		Description: "Append a line to an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.show",

		Description: "Show an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.hide",

		Description: "Hide an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.clear",

		Description: "Clear an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.outputChannel.dispose",

		Description: "Dispose an output channel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.terminal.sendText",

		Description: "Send text to a terminal handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.terminal.show",

		Description: "Show a terminal handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.terminal.hide",

		Description: "Hide a terminal handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.terminal.dispose",

		Description: "Dispose a terminal handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.webviewPanel.postMessage",

		Description: "Post a message to a webview panel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.webviewPanel.reveal",

		Description: "Reveal a webview panel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.webviewPanel.dispose",

		Description: "Dispose a webview panel handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.treeView.reveal",

		Description: "Reveal a tree view handle item",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.treeView.dispose",

		Description: "Dispose a tree view handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.setItems",

		Description: "Set items on a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.setActiveItems",

		Description: "Set active items on a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.show",

		Description: "Show a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.hide",

		Description: "Hide a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.accept",

		Description: "Accept a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.quickPick.dispose",

		Description: "Dispose a quick pick handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.inputBox.setValue",

		Description: "Set the value of an input box handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.inputBox.show",

		Description: "Show an input box handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.inputBox.hide",

		Description: "Hide an input box handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.inputBox.accept",

		Description: "Accept an input box handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.inputBox.dispose",

		Description: "Dispose an input box handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.statusBarItem.setText",

		Description: "Set the text of a status-bar item handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.statusBarItem.show",

		Description: "Show a status-bar item handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.statusBarItem.hide",

		Description: "Hide a status-bar item handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "window.statusBarItem.dispose",

		Description: "Dispose a status-bar item handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "languages.diagnosticCollection.set",

		Description: "Set diagnostics on a diagnostic collection handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "languages.diagnosticCollection.delete",

		Description: "Delete diagnostics for a URI",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "languages.diagnosticCollection.clear",

		Description: "Clear a diagnostic collection handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "languages.diagnosticCollection.dispose",

		Description: "Dispose a diagnostic collection handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "env.telemetryLogger.logUsage",

		Description: "Log a usage telemetry event",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "env.telemetryLogger.logError",

		Description: "Log an error telemetry event",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "env.telemetryLogger.dispose",

		Description: "Dispose a telemetry logger handle",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "env.telemetryLogger.onDidChangeLogLevel",

		Description: "Subscribe to log-level changes",

		Shape: super::Shape::Enum::Event,
	},
	Row {
		Name: "env.telemetryLogger.entries",

		Description: "Read recorded telemetry entries",

		Shape: super::Shape::Enum::Handle,
	},
	Row {
		Name: "languages.registerMultiDocumentHighlightProvider",

		Description: "Register a multi-document highlight provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "languages.registerNewSymbolNamesProvider",

		Description: "Register a new-symbol-names provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "languages.registerStructuralDiffProvider",

		Description: "Register a structural-diff provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "notebooks.registerNotebookSerializer",

		Description: "Register a notebook serializer",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "notebooks.createNotebookControllerDetectionTask",

		Description: "Create a controller detection task",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "notebooks.registerKernelSourceActionProvider",

		Description: "Register a kernel source action provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.computeEmbeddings",

		Description: "Compute embeddings",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.embeddingModels",

		Description: "List embedding models",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.registerEmbeddingsProvider",

		Description: "Register an embeddings provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.registerToolDefinition",

		Description: "Register a tool definition",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.fileIsIgnored",

		Description: "Whether a file is ignored",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.registerIgnoredFileProvider",

		Description: "Register an ignored-file provider",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.mcpServerDefinitions",

		Description: "List MCP server definitions",

		Shape: super::Shape::Enum::Api,
	},
	Row {
		Name: "lm.onDidChangeMcpServerDefinitions",

		Description: "Subscribe to MCP server definition changes",

		Shape: super::Shape::Enum::Event,
	},
	Row {
		Name: "lm.onDidChangeEmbeddingModels",

		Description: "Subscribe to embedding model changes",

		Shape: super::Shape::Enum::Event,
	},
	Row {
		Name: "lm.onDidChangeChatRequestTools",

		Description: "Subscribe to chat request tool changes",

		Shape: super::Shape::Enum::Event,
	},
];

/// The one authored upstream-surface exclusion table.
pub const Exclusions: &[Exclusion] = &[
	Exclusion {
		Name: "env.clipboard",

		Reason: "Handle base property; the clipboard handle methods are declared policy rows.",
	},
	Exclusion {
		Name: "env.isAppPortable",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "env.onDidChangeTelemetryEnabled",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "env.onDidChangeShell",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "env.onDidChangeLogLevel",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "window.tabGroups",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "window.visibleNotebookEditors",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "window.activeNotebookEditor",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "window.withScmProgress",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "workspace.fs",

		Reason: "Handle base property; the workspace.fs handle methods are declared policy rows.",
	},
	Exclusion {
		Name: "workspace.isAgentManaged",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "workspace.notebookDocuments",

		Reason: "Not exposed by the Grove API bridge.",
	},
	Exclusion {
		Name: "languages.getDiagnostics",

		Reason: "Not exposed by the Grove API bridge.",
	},
];

/// Validates every policy and exclusion row.
pub fn Validate() -> Result<(), String> {
	for (Index, Row) in Rows.iter().enumerate() {
		if Row.Name.trim().is_empty() {
			return Err(format!(
				"grove api bridge policy row {Index} has no name"
			));
		}

		if Row.Description.trim().is_empty() {
			return Err(format!(
				"grove api bridge policy `{}` has no description",
				Row.Name
			));
		}

		if Rows[..Index].iter().any(|Other| Other.Name == Row.Name) {
			return Err(format!(
				"grove api bridge policy `{}` is declared twice",
				Row.Name
			));
		}
	}

	for (Index, Row) in Exclusions.iter().enumerate() {
		if Row.Name.trim().is_empty() {
			return Err(format!(
				"grove api bridge exclusion row {Index} has no name"
			));
		}

		if Row.Reason.trim().is_empty() {
			return Err(format!(
				"grove api bridge exclusion `{}` has no reason",
				Row.Name
			));
		}

		if Exclusions[..Index].iter().any(|Other| Other.Name == Row.Name) {
			return Err(format!(
				"grove api bridge exclusion `{}` is declared twice",
				Row.Name
			));
		}
	}

	Ok(())
}
