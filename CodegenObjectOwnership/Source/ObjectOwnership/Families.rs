//! # CodegenObjectOwnership::ObjectOwnership::Families: derive the ownership and provider family rows from versioned upstream facts
//!
//! ## Contract
//!
//! - `Fn(Store_Path) -> Result<Derived, String>`: reads the versioned upstream
//!   `Store::Upstream::VSCodeProtocol`, `Store::Upstream::VSCodeAPI` and
//!   `Store::Upstream::FactSnapshot` facts and derives the
//!   provider-registration and per-object ownership family rows from the
//!   upstream shapes/methods/API declarations. A family whose upstream evidence
//!   is absent is omitted (old-version compatibility); provenance is
//!   `upstream=<version>@<digest>`.
//! - `Emit(LandRoot, Derived, DryRun) -> Result<bool, String>`: writes the
//!   generated `ObjectOwnershipTable.rs` and `ProviderRegistrationTable.rs`
//!   projections only when bytes differ (or compares on a dry run).
//!
//! ## Limits
//!
//! - Family metadata templates (key kind, policy, runtime registry anchors) are
//!   derivation rules; the family list itself is gated on upstream facts.
//! - Does not validate runtime registries;
//!   `ObjectOwnership::Verify_Runtime_Registries` does.

/// The derived rows and provenance.
#[derive(Clone)]
pub struct Derived {
	pub Ownership: Vec<Common::ObjectOwnership::Row::Row>,

	pub Providers: Vec<Common::Provider::Registration::Row>,

	pub Provenance: String,
}

/// Derive the family rows from versioned upstream facts.
pub fn Fn(Store_Path: &Path) -> Result<Derived, String> {
	let Protocol = Store::Upstream::VSCodeProtocol::Read(Store_Path)
		.map_err(|Why| format!("ownership families: protocol facts: {Why}"))?;

	let API = Store::Upstream::VSCodeAPI::Read(Store_Path)
		.map_err(|Why| format!("ownership families: API facts: {Why}"))?;

	let Provenance =
		match Store::Upstream::FactSnapshot::Read_Manifest(Store_Path) {
			Ok(Manifest)
				if !Manifest.Upstream.Version.is_empty()
					|| !Manifest.Upstream.Digest.is_empty() =>
			{
				format!(
					"upstream={}@{}",
					Manifest.Upstream.Version, Manifest.Upstream.Digest
				)
			},

			_ => String::from("upstream=unknown"),
		};

	let mut Ownership = Vec::new();

	let mut Providers = Vec::new();

	for Slug in [
		"status-item",
		"scm-provider",
		"command",
		"webview",
		"terminal",
		"test",
		"debug",
		"language-provider",
		"diagnostic",
		"decoration",
		"task",
		"comment",
		"notebook",
		"chat",
	] {
		if Detect(&Protocol, &API, Slug) {
			Ownership.push(
				Ownership_Row(Slug).ok_or_else(|| {
					format!("no ownership metadata for {Slug}")
				})?,
			);
		}
	}

	for Slug in [
		"language-provider",
		"diagnostic",
		"decoration",
		"scm-provider",
		"test",
		"debug",
		"webview",
		"terminal",
		"task",
		"comment",
		"notebook",
		"chat",
	] {
		if Detect(&Protocol, &API, Slug) {
			Providers.push(
				Provider_Row(Slug).ok_or_else(|| {
					format!("no provider metadata for {Slug}")
				})?,
			);
		}
	}

	Ok(Derived { Ownership, Providers, Provenance })
}

/// Whether the upstream facts declare the family evidence.
fn Detect(
	Protocol: &Store::Upstream::VSCodeProtocol::Fact,

	API: &[Store::Upstream::VSCodeAPI::Type],

	Slug: &str,
) -> bool {
	match Slug {
		"status-item" => {
			API.iter().any(|A| {
				A.Key.contains("createStatusBarItem")
					|| A.Key.contains("StatusBarItem")
			}) || Protocol
				.Methods
				.iter()
				.any(|M| M.Method.contains("statusBar"))
		},

		"scm-provider" => {
			Protocol.Shapes.iter().any(|S| S.Name.starts_with("MainThreadSCM"))
				|| API.iter().any(|A| A.Key.starts_with("scm."))
		},

		"command" => {
			API.iter().any(|A| A.Key.starts_with("commands."))
				|| Protocol
					.Methods
					.iter()
					.any(|M| M.Method.contains("executeCommand"))
		},

		"webview" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadWebview"))
				|| API.iter().any(|A| A.Key.contains("registerWebview"))
		},

		"terminal" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadTerminal"))
				|| API.iter().any(|A| {
					A.Key.starts_with("window.registerTerminal")
						|| A.Key.starts_with("window.createTerminal")
				})
		},

		"test" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadTesting"))
				|| API.iter().any(|A| A.Key.starts_with("tests."))
		},

		"debug" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadDebug"))
				|| API.iter().any(|A| A.Key.starts_with("debug."))
		},

		"language-provider" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadLanguageFeatures"))
				|| API.iter().any(|A| {
					A.Key.starts_with("languages.register")
						&& A.Key.contains("Provider")
				})
		},

		"diagnostic" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadDiagnostics"))
				|| API
					.iter()
					.any(|A| A.Key.contains("createDiagnosticCollection"))
		},

		"decoration" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadEditors"))
				|| API
					.iter()
					.any(|A| A.Key.contains("createTextEditorDecorationType"))
		},

		"task" => {
			Protocol.Shapes.iter().any(|S| S.Name.starts_with("MainThreadTask"))
				|| API.iter().any(|A| A.Key.starts_with("tasks."))
		},

		"comment" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadComments"))
				|| API.iter().any(|A| A.Key.starts_with("comments."))
		},

		"notebook" => {
			Protocol
				.Shapes
				.iter()
				.any(|S| S.Name.starts_with("MainThreadNotebook"))
				|| API.iter().any(|A| A.Key.starts_with("notebooks."))
		},

		"chat" => {
			Protocol.Shapes.iter().any(|S| {
				S.Name.starts_with("MainThreadChat")
					|| S.Name.starts_with("MainThreadLanguageModels")
			}) || API
				.iter()
				.any(|A| A.Key.starts_with("chat.") || A.Key.starts_with("lm."))
		},

		_ => false,
	}
}

/// One derived ownership family row.
fn Ownership_Row(Slug: &str) -> Option<Common::ObjectOwnership::Row::Row> {
	Some(match Slug {
		"status-item" => {
			Row {
				Family: Family::StatusItem,

				Symbol: "StatusItem",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Upsert,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/StatusBarProvider + Sky/InstallStatusbar (stock renderer owns native entries)",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs",
						Symbol: "ActiveStatusBarItems",
						Role: "authoritative status bar entry map declaration",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs",
						Symbol: "ActiveStatusBarItems",
						Role: "status bar entry upsert path",
					},
					Runtime_Registry {
						Path: "Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
						Symbol: "MessageAccessors",
						Role: "transient status message accessor mirror",
					},
				],

				Dom_Prefix: "status.",

				Dom_Attribute: "id",

				Docs: "Status bar entry id and transient status message id; extension entries upsert by id, transient messages are owned by Mountain/Vine.",
			}
		},

		"scm-provider" => {
			Row {
				Family: Family::SCMProvider,

				Symbol: "SCMProvider",

				ID_Shape: IDShape::NumericHandle,

				Registration: Registration::Exclusive,

				Disposal: Disposal::SessionScope,

				Owner_Role: OwnerRole::StockRenderer,

				Authority: "Stock renderer MainThreadSCM + git extension provider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
						Symbol: "MainThreadSCMShape",
						Role: "stock renderer SCM ownership rows",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Test/App/FunctionalSmoke/Scenario/SCM/ProviderUniqueness.mjs",
						Symbol: "orphanDomSCMHandles",
						Role: "SCM DOM handle orphan audit probe",
					},
				],

				Dom_Prefix: "scm",

				Dom_Attribute: "id",

				Docs: "SCM provider handle rendered as scm<handle>; stock MainThreadSCM owns providers, Mountain keeps only native git data side effects.",
			}
		},

		"command" => {
			Row {
				Family: Family::Command,

				Symbol: "Command",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Exclusive,

				Disposal: Disposal::OwnerScope,

				Owner_Role: OwnerRole::Extension,

				Authority: "Common/Rest ContributionRegistry + Mountain Command/Registry",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Generated/Rest/Commands.rs",
						Symbol: "pub const ALL",
						Role: "generated full command catalogue",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
						Symbol: "CONTRIBUTION_COMMANDS",
						Role: "generated command dispatch rows (Source/Owner/Dispatch/Reply/Reason + merged Side)",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Command/Registry.rs",
						Symbol: "Contribution_Command_Of",
						Role: "runtime command dispatch lookup",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs",
						Symbol: "RouteHandlers",
						Role: "native command registration path",
					},
				],

				Dom_Prefix: "command.",

				Dom_Attribute: "data-command-id",

				Docs: "Command id from generated contribution rows plus native and extension registrations; duplicate ids are refused by the ledger and the command-id uniqueness gate.",
			}
		},

		"webview" => {
			Row {
				Family: Family::Webview,

				Symbol: "Webview",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/WebviewProvider + WebviewState",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs",
						Symbol: "ActiveWebviews",
						Role: "webview state map keyed by webview handle",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs",
						Symbol: "Webviews.Contains",
						Role: "webview handle existence check",
					},
				],

				Dom_Prefix: "webview-",

				Dom_Attribute: "id",

				Docs: "Webview panel or view handle; one owner per handle, disposed with the panel.",
			}
		},

		"terminal" => {
			Row {
				Family: Family::Terminal,

				Symbol: "Terminal",

				ID_Shape: IDShape::NumericHandle,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/TerminalProvider + Terminals TerminalState",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals.rs",
						Symbol: "ActiveTerminals",
						Role: "terminal state map keyed by terminal id",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",
						Symbol: "TerminalState",
						Role: "terminal provider lifecycle owner",
					},
				],

				Dom_Prefix: "terminal-",

				Dom_Attribute: "id",

				Docs: "Terminal instance id minted by TerminalState.GetNextTerminalIdentifier; one owner per instance, disposed on exit.",
			}
		},

		"test" => {
			Row {
				Family: Family::Test,

				Symbol: "Test",

				ID_Shape: IDShape::Mixed,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/TestProvider + MainThread.Testing",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/Contract/ImplTesting.rs",
						Symbol: "TestFollowupProviders",
						Role: "test followup provider handles",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs",
						Symbol: "CreateTestRun",
						Role: "test run handle minting",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs",
						Symbol: "NextRunID",
						Role: "test run id counter and run registry",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs",
						Symbol: "TestFollowupProviders",
						Role: "shared test followup provider registry",
					},
				],

				Dom_Prefix: "test-",

				Dom_Attribute: "id",

				Docs: "Test controller id, test-run-<N> run handle and followup provider handle; one owner per controller and run.",
			}
		},

		"debug" => {
			Row {
				Family: Family::Debug,

				Symbol: "Debug",

				ID_Shape: IDShape::Mixed,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/DebugState + DebugProvider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs",
						Symbol: "DebugAdapterHandles",
						Role: "debug session, adapter handle and breakpoint state maps",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState/RegisterDebugConfigurationProvider.rs",
						Symbol: "ProviderHandle",
						Role: "debug configuration provider handle registration",
					},
				],

				Dom_Prefix: "debug-",

				Dom_Attribute: "id",

				Docs: "Debug session id, adapter handle, configuration provider handle and breakpoint id; one owner per session and provider handle.",
			}
		},

		"language-provider" => {
			Row {
				Family: Family::LanguageProvider,

				Symbol: "LanguageProvider",

				ID_Shape: IDShape::NumericHandle,

				Registration: Registration::Exclusive,

				Disposal: Disposal::OwnerScope,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/ExtensionState ProviderRegistration + LanguageFeatureProvider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs",
						Symbol: "LanguageProviders",
						Role: "language provider state map keyed by u32 handle",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/RegisterProvider.rs",
						Symbol: "RegisterProvider",
						Role: "language provider registration path",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs",
						Symbol: "RegisterProvider",
						Role: "language feature provider registration path",
					},
				],

				Dom_Prefix: "language-",

				Dom_Attribute: "id",

				Docs: "Language provider handle minted by ExtensionRegistry.GetNextProviderHandle and stored in ProviderRegistration; unregister or extension deactivation disposes the handle.",
			}
		},

		"diagnostic" => {
			Row {
				Family: Family::Diagnostic,

				Symbol: "Diagnostic",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/FeatureState::Diagnostics + ProviderRegistration",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics.rs",
						Symbol: "DiagnosticsMap",
						Role: "diagnostic collection map keyed by owner id",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics/SetByOwner.rs",
						Symbol: "Registrations",
						Role: "diagnostic owner registration path",
					},
				],

				Dom_Prefix: "diagnostic-",

				Dom_Attribute: "id",

				Docs: "Diagnostic collection owner id; repeated sets by the same owner replace that owner's collection.",
			}
		},

		"decoration" => {
			Row {
				Family: Family::Decoration,

				Symbol: "Decoration",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/FeatureState::Decorations + DecorationsState",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState.rs",
						Symbol: "KnownTypeKeys",
						Role: "decoration type key set",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/RegisterTypeKey.rs",
						Symbol: "RegisterTypeKey",
						Role: "decoration type key registration path",
					},
				],

				Dom_Prefix: "decoration-",

				Dom_Attribute: "id",

				Docs: "Decoration type keys lazily registered by the decorations state; the first registration wins and a duplicate is refused.",
			}
		},

		"task" => {
			Row {
				Family: Family::Task,

				Symbol: "Task",

				ID_Shape: IDShape::NumericHandle,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/FeatureState::Tasks + TaskProvider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks.rs",
						Symbol: "TaskProviders",
						Role: "ext-host task provider map keyed by provider handle",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks/RegisterProvider.rs",
						Symbol: "RegisterProvider",
						Role: "task provider registration path",
					},
				],

				Dom_Prefix: "task-",

				Dom_Attribute: "id",

				Docs: "Ext-host task providers keyed by their numeric provider handle; the task type is the owner identity.",
			}
		},

		"comment" => {
			Row {
				Family: Family::Comment,

				Symbol: "Comment",

				ID_Shape: IDShape::StableIdentifier,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/MainThread.Services CommentControllers + CommentsProvider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs",
						Symbol: "CommentControllers",
						Role: "comment controller registry",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Language/CommentsProvider.rs",
						Symbol: "CommentControllers",
						Role: "comment controller registration path",
					},
				],

				Dom_Prefix: "comment-",

				Dom_Attribute: "id",

				Docs: "Comment controllers keyed by their minted handle text; comment threads stay under CommentThreads.",
			}
		},

		"notebook" => {
			Row {
				Family: Family::Notebook,

				Symbol: "Notebook",

				ID_Shape: IDShape::Mixed,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/FeatureState::MainThread.Notebooks + NotebookProvider",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/NotebookState.rs",
						Symbol: "Serializers",
						Role: "notebook serializer and controller registry",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/Environment/Core/NotebookProvider.rs",
						Symbol: "HydrateNotebookFromEnvironment",
						Role: "notebook provider hydration path",
					},
				],

				Dom_Prefix: "notebook-",

				Dom_Attribute: "id",

				Docs: "Notebook serializer, controller, renderer, status-bar and kernel source-action providers keyed by scoped handle or id.",
			}
		},

		"chat" => {
			Row {
				Family: Family::Chat,

				Symbol: "Chat",

				ID_Shape: IDShape::Mixed,

				Registration: Registration::Exclusive,

				Disposal: Disposal::Explicit,

				Owner_Role: OwnerRole::Extension,

				Authority: "Mountain/FeatureState::MainThread.Chat + ChatState",

				Runtime_Registries: &[
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ChatState.rs",
						Symbol: "Agents",
						Role: "chat agent and provider registry",
					},
					Runtime_Registry {
						Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ChatState/ImplDefault.rs",
						Symbol: "Registrations",
						Role: "chat provider registration ledger",
					},
				],

				Dom_Prefix: "chat-",

				Dom_Attribute: "id",

				Docs: "Chat agent, completion, participant, customization, prompt-file, session-content, context, debug-log and custom-agent providers keyed by scoped id or handle text.",
			}
		},

		_ => return None,
	})
}

/// One derived provider-registration family row.
fn Provider_Row(Slug: &str) -> Option<Common::Provider::Registration::Row> {
	use Common::Provider::Registration::{Family, Key_Kind, Row};

	Some(match Slug {
		"language-provider" => {
			Row {
				Family: Family::LanguageFeatures,

				Name: "language-provider",

				Key_Kind: Key_Kind::Identifier,

				Selector: true,

				Owner: "Mountain/ExtensionState::ProviderRegistration",

				Storage: "LanguageProviders",

				Docs: "Language-feature providers keyed by scoped identifier (handle:<n> for Mountain provider handles, registry:<registryKey> for Sky registry entries); selector matching stays in ProviderRegistration::GetProvidersForDocument.",
			}
		},

		"diagnostic" => {
			Row {
				Family: Family::Diagnostics,

				Name: "diagnostic",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::Diagnostics",

				Storage: "DiagnosticsMap",

				Docs: "Diagnostic collections keyed by owner id; repeated sets by the same owner replace that owner's collection.",
			}
		},

		"decoration" => {
			Row {
				Family: Family::Decorations,

				Name: "decoration",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::Decorations",

				Storage: "KnownTypeKeys",

				Docs: "Decoration type keys lazily registered by the decorations state; the first registration wins and a duplicate is refused.",
			}
		},

		"scm-provider" => {
			Row {
				Family: Family::SourceControlManagement,

				Name: "scm-provider",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/Sky SCM single owner",

				Storage: "none (SCM registration closed)",

				Docs: "SCM provider ids; the SCM single-owner closure removed Mountain SCM state, so the row keeps the typed id key for providers that register through the broker.",
			}
		},

		"test" => {
			Row {
				Family: Family::Tests,

				Name: "test",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/TestProviderState + MainThread.Testing",

				Storage: "Controllers",

				Docs: "Test controllers keyed by controller identifier; the controller mirror is MainThread.Testing.Controllers.",
			}
		},

		"debug" => {
			Row {
				Family: Family::Debug,

				Name: "debug",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::Debug",

				Storage: "DebugConfigurationProviders / DebugAdapterDescriptorFactories",

				Docs: "Debug configuration providers and adapter descriptor factories keyed by scoped provider handle (configuration:<handle>, factory:<handle>); per-debug-type order stays in DebugConfigurationProviderLists.",
			}
		},

		"webview" => {
			Row {
				Family: Family::Webviews,

				Name: "webview",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::Webviews",

				Storage: "ViewProviders / Serializers",

				Docs: "Webview view providers and panel serializers keyed by view:<id> or serializer:<viewType>; the stored registration carries the sidecar and handle.",
			}
		},

		"terminal" => {
			Row {
				Family: Family::Terminals,

				Name: "terminal",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/MainThread.Services",

				Storage: "TerminalQuickFixProviders / TerminalCompletionProviders",

				Docs: "Terminal quick-fix and completion providers keyed by scoped provider handle; terminal profiles belong to the terminal-profile owner.",
			}
		},

		"task" => {
			Row {
				Family: Family::Tasks,

				Name: "task",

				Key_Kind: Key_Kind::Handle,

				Selector: false,

				Owner: "Mountain/FeatureState::Tasks",

				Storage: "TaskProviders",

				Docs: "Ext-host task providers keyed by their numeric provider handle; the task type is the owner identity.",
			}
		},

		"comment" => {
			Row {
				Family: Family::Comments,

				Name: "comment",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/MainThread.Services",

				Storage: "CommentControllers",

				Docs: "Comment controllers keyed by their minted handle text; comment threads stay under CommentThreads.",
			}
		},

		"notebook" => {
			Row {
				Family: Family::Notebooks,

				Name: "notebook",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::MainThread.Notebooks",

				Storage: "Serializers / Controllers / Renderers / CellStatusBarProviders / KernelSourceActionProviders",

				Docs: "Notebook serializer, controller, renderer, status-bar and kernel source-action providers keyed by scoped handle or id.",
			}
		},

		"chat" => {
			Row {
				Family: Family::Chat,

				Name: "chat",

				Key_Kind: Key_Kind::Identifier,

				Selector: false,

				Owner: "Mountain/FeatureState::MainThread.Chat + Services",

				Storage: "Agents / AgentCompletionsProviders / ParticipantDetectionProviders / SessionCustomizationProviders / PromptFileProviders / SessionContentProviders / ContextProviders / DebugLogProviders / ChatCustomProvider registries",

				Docs: "Chat agent, completion, participant, customization, prompt-file, session-content, context, debug-log and custom-agent providers keyed by scoped id or handle text.",
			}
		},

		_ => return None,
	})
}

/// Write or compare the generated family table projections.
pub fn Emit(
	LandRoot: &Path,

	Derived: &Derived,

	DryRun: bool,
) -> Result<bool, String> {
	let Ownership_Text =
		Render_Ownership_Table(&Derived.Ownership, &Derived.Provenance);

	let Provider_Text =
		Render_Provider_Table(&Derived.Providers, &Derived.Provenance);

	let Ownership_At = LandRoot.join(
		"Element/Common/Configuration/Source/Generated/ObjectOwnershipTable.rs",
	);

	let Provider_At = LandRoot.join(
		"Element/Common/Configuration/Source/Generated/ProviderRegistrationTable.rs",
	);

	if DryRun {
		let Changed_Ownership = std::fs::read_to_string(&Ownership_At)
			.map(|Old| Old != Ownership_Text)
			.unwrap_or(true);

		let Changed_Provider = std::fs::read_to_string(&Provider_At)
			.map(|Old| Old != Provider_Text)
			.unwrap_or(true);

		return Ok(Changed_Ownership || Changed_Provider);
	}

	Hosted::File::Writes::WriteChanged::Fn(&Ownership_At, &Ownership_Text)
		.map_err(|Why| format!("ownership table: {Why}"))?;

	Hosted::File::Writes::WriteChanged::Fn(&Provider_At, &Provider_Text)
		.map_err(|Why| format!("provider table: {Why}"))?;

	Ok(true)
}

fn Render_Ownership_Table(
	Rows: &[Common::ObjectOwnership::Row::Row],

	Provenance: &str,
) -> String {
	let Provenance_Literal = Hosted::Code::Literal::Fn(Provenance);

	let Provenance_Doc =
		format!("Provenance of the derived family rows ({Provenance}).");

	let Row_Tokens: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Variant_Ident(&format!("{:?}", Row.Family));

			let ID_Shape = Variant_Ident(&format!("{:?}", Row.ID_Shape));

			let Registration =
				Variant_Ident(&format!("{:?}", Row.Registration));

			let Disposal = Variant_Ident(&format!("{:?}", Row.Disposal));

			let Owner_Role = Variant_Ident(&format!("{:?}", Row.Owner_Role));

			let Symbol = Hosted::Code::Literal::Fn(&Row.Symbol);

			let Authority = Hosted::Code::Literal::Fn(&Row.Authority);

			let Dom_Prefix = Hosted::Code::Literal::Fn(&Row.Dom_Prefix);

			let Dom_Attribute = Hosted::Code::Literal::Fn(&Row.Dom_Attribute);

			let Docs = Hosted::Code::Literal::Fn(&Row.Docs);

			let Registries: Vec<proc_macro2::TokenStream> = Row
				.Runtime_Registries
				.iter()
				.map(|Registry| {
					let Path = Hosted::Code::Literal::Fn(&Registry.Path);

					let Symbol = Hosted::Code::Literal::Fn(&Registry.Symbol);

					let Role = Hosted::Code::Literal::Fn(&Registry.Role);

					quote! { Runtime_Registry { Path:#Path, Symbol:#Symbol, Role:#Role } }
				})
				.collect();

			quote! {
				Row {
					Family: Family::#Family,
					Symbol: #Symbol,
					ID_Shape: IDShape::#ID_Shape,
					Registration: Registration::#Registration,
					Disposal: Disposal::#Disposal,
					Owner_Role: OwnerRole::#Owner_Role,
					Authority: #Authority,
					Runtime_Registries: &[#(#Registries),*],
					Dom_Prefix: #Dom_Prefix,
					Dom_Attribute: #Dom_Attribute,
					Docs: #Docs,
				}
			}
		})
		.collect();

	let Tokens = quote! {
		#[doc = #Provenance_Doc]
		pub const PROVENANCE:&str = #Provenance_Literal;

		/// The derived per-object ownership family rows.
		pub const Rows:&[Row] = &[ #(#Row_Tokens),* ];
	};

	let Header = "// # Common::Generated::ObjectOwnershipTable: generated per-object ownership family table\n\
//\n\
// ## Contract\n\
//\n\
// - `PROVENANCE`: upstream version@digest stamp of the derived rows.\n\
// - `Rows`: one derived `Row` per owned object family with `Family`, `Symbol`, `ID_Shape`, `Registration`, `Disposal`, `Owner_Role`, `Authority`, `Runtime_Registries`, `Dom_Prefix`, `Dom_Attribute` and `Docs`.\n\
//\n\
// ## Limits\n\
//\n\
// - Derived from versioned upstream VS Code facts with compatibility overlays; edit the upstream facts and regenerate with `Maintain Codegen ObjectOwnership`, never this included fragment.\n\
// Generated by Maintain Codegen ObjectOwnership; do not edit.\n\
// Derived from versioned upstream VS Code facts (Store::Upstream) with compatibility overlays.";

	Hosted::Code::Pretty::Fn(Tokens, Header)
}

fn Render_Provider_Table(
	Rows: &[Common::Provider::Registration::Row],

	Provenance: &str,
) -> String {
	let Provenance_Literal = Hosted::Code::Literal::Fn(Provenance);

	let Provenance_Doc = format!(
		"Provenance of the derived provider-registration family rows ({Provenance})."
	);

	let Variant_Tokens: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Variant_Ident(&format!("{:?}", Row.Family));

			quote! { #Family, }
		})
		.collect();

	let All_Tokens: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Variant_Ident(&format!("{:?}", Row.Family));

			quote! { Family::#Family, }
		})
		.collect();

	let As_Str_Arms: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Variant_Ident(&format!("{:?}", Row.Family));

			let Name = Hosted::Code::Literal::Fn(&Row.Name);

			quote! { Family::#Family => #Name, }
		})
		.collect();

	let Row_Tokens: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Variant_Ident(&format!("{:?}", Row.Family));

			let Name = Hosted::Code::Literal::Fn(&Row.Name);

			let Key_Kind = Variant_Ident(&format!("{:?}", Row.Key_Kind));

			let Owner = Hosted::Code::Literal::Fn(&Row.Owner);

			let Storage = Hosted::Code::Literal::Fn(&Row.Storage);

			let Docs = Hosted::Code::Literal::Fn(&Row.Docs);

			let Selector = Row.Selector;

			quote! {
				Row {
					Family: Family::#Family,
					Name: #Name,
					Key_Kind: Key_Kind::#Key_Kind,
					Selector: #Selector,
					Owner: #Owner,
					Storage: #Storage,
					Docs: #Docs,
				}
			}
		})
		.collect();

	let Tokens = quote! {
		#[doc = #Provenance_Doc]
		pub const PROVENANCE:&str = #Provenance_Literal;

		/// One provider-registration family.
		#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
		pub enum Family {
			#(#Variant_Tokens)*
		}

		impl Family {
			/// Every family in table order.
			pub const All:&'static [Family] = &[ #(#All_Tokens)* ];

			/// Canonical family name (the matching ObjectOwnership family slug).
			pub const fn As_Str(self) -> &'static str {
				match self { #(#As_Str_Arms)* }
			}

			/// Parses the canonical family name.
			pub fn From_Str(Text:&str) -> Option<Self> {
				Self::All.iter().copied().find(|Each| Each.As_Str() == Text)
			}

			/// The family's derived row.
			pub fn Row(self) -> &'static Row { &Rows[self as usize] }
		}

		/// The derived provider-registration family rows.
		pub const Rows:&[Row] = &[ #(#Row_Tokens),* ];
	};

	let Header = "// # Common::Generated::ProviderRegistrationTable: generated provider-registration family table\n\
//\n\
// ## Contract\n\
//\n\
// - `PROVENANCE`: upstream version@digest stamp of the derived rows.\n\
// - `Family`: the closed provider-registration family set in table order; `Family::All`, `Family::As_Str` and `Family::From_Str` are exact inverses over the canonical ObjectOwnership family slug.\n\
// - `Family::Row` returns the derived row at `Rows[self as usize]`; `Rows` holds one derived `Row` per family with `Name`, `Key_Kind`, `Selector`, `Owner`, `Storage` and `Docs`.\n\
//\n\
// ## Limits\n\
//\n\
// - Derived from versioned upstream VS Code facts with compatibility overlays; edit the upstream facts and regenerate with `Maintain Codegen ObjectOwnership`, never this included fragment.\n\
// Generated by Common Build from Maintain Codegen ObjectOwnership (upstream facts); do not edit.\n\
// Derived from versioned upstream VS Code facts (Store::Upstream) with compatibility overlays.";

	Hosted::Code::Pretty::Fn(Tokens, Header)
}

/// Parse one generated enum variant identifier.
fn Variant_Ident(Value: &str) -> syn::Ident {
	syn::Ident::new(Value, proc_macro2::Span::call_site())
}

/// Validates one Derived row: Provenance is required.
pub fn Validate_Derived(Body: &Derived) -> Result<(), String> {
	if Body.Provenance.trim().is_empty() {
		return Err(String::from(
			"CodegenObjectOwnershipDerived: Provenance is required",
		));
	}

	Ok(())
}

// Canonical CodegenObjectOwnershipDerived Container kind (`Body = Derived`).
Carrier::Define_Container_Kind!(
	DerivedKind,
	"CodegenObjectOwnershipDerived",
	Derived,
	Columns = ["Ownership", "Providers", "Provenance"],
	Validate = Validate_Derived
);

/// Canonical Container row for one Derived.
pub type DerivedContainer = Carrier::Row<DerivedKind>;

impl Derived {
	/// Wraps this Derived row as one canonical Container row.
	pub fn As_Container(&self) -> DerivedContainer {
		DerivedContainer::From_Body(
			format!("CodegenObjectOwnershipDerived:{}", self.Provenance),
			self.clone(),
		)
	}
}

use std::path::Path;

use Common::ObjectOwnership::{
	Disposal::ObjectOwnershipDisposalEnum as Disposal,
	Family::ObjectOwnershipFamilyEnumType as Family,
	IDShape::ObjectOwnershipIDShapeEnum as IDShape,
	OwnerRole::ObjectOwnershipOwnerRoleEnum as OwnerRole,
	Registration::ObjectOwnershipRegistrationEnum as Registration,
	Row::{Row, Runtime_Registry},
};
use quote::quote;
