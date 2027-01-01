//! # Contract::Families::Definition: typed schema for the remaining MainThread DTO families
//!
//! ## Contract
//!
//! - `Types()` returns one `Contract::Model::Type_Def` per upstream MainThread
//!   DTO shape, in family order (Terminal, Task, Debug, Notebook, Comments,
//!   Webview, Authentication, Telemetry, TreeView, Output, Configuration,
//!   Workspace, Chat, Testing). Field wire names, optionality (`?`), arrays,
//!   references and opaque `json` slots are transcribed from the upstream
//!   interface body and drift-checked by the shared pin checkers.
//! - `Inputs` lists every authoritative file the pins read beyond
//!   `Contract::Facts::Inputs`; the DTO fingerprint must hash each one.
//! - Every type carries exactly one pin: `upstream-type` for upstream TS
//!   interfaces, `rust-dto` for Common/Mountain Rust producer structs, and
//!   `emit-keys` for a Mountain emitted payload.
//!
//! ## Limits
//!
//! - Pure data; validation, pin checks and rendering live in `Contract::Facts`,
//!   `Contract::Render` and `Contract::Families::Fold`.
//! - Complex TypeScript unions (`string | undefined`, enum references,
//!   `UriComponents`, `VSBuffer`, markdown, ranges) stay opaque `json`.

use super::super::Model::{Field, Pin, Type_Def, Type_Expr};

const Protocol:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts";

const Tasks_Source:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/shared/tasks.ts";

const Testing_Source:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/testing/common/testTypes.ts";

const Views_Source:&str =
	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/common/views.ts";

const Webview_DTO:&str =
	"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs";

const TreeView_Options_DTO:&str = "Element/Common/Configuration/Source/Services/Surface/TreeView/DTO/Options.rs";

const Telemetry_DTO:&str = "Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/TelemetryConfiguration.rs";

/// Authoritative inputs beyond `Contract::Facts::Inputs`, in fingerprint order.
pub const Inputs:&[&str] = &[
	Tasks_Source,

	Testing_Source,

	Views_Source,

	Webview_DTO,

	TreeView_Options_DTO,

	Telemetry_DTO,
];

fn Primitive(Name:&str) -> Type_Expr { Type_Expr::Primitive(Name.to_string()) }

fn Reference(Name:&str) -> Type_Expr { Type_Expr::Ref { Ref:Name.to_string() } }

fn Array_Of(Inner:Type_Expr) -> Type_Expr {

	Type_Expr::Array { Array:Box::new(Inner) }
}

fn Field_(Name:&str, Type:Type_Expr) -> Field {

	Field {
		Name:Name.to_string(),

		Type,

		Optional:false,

		Nullable:false,

		Alias:Vec::new(),

		Doc:String::new(),
	}
}

fn Optional_(Name:&str, Type:Type_Expr) -> Field {

	Field { Optional:true, ..Field_(Name, Type) }
}

fn Text(Name:&str) -> Field { Field_(Name, Primitive("string")) }

fn Optional_Text(Name:&str) -> Field { Optional_(Name, Primitive("string")) }

fn Flag(Name:&str) -> Field { Field_(Name, Primitive("boolean")) }

fn Optional_Flag(Name:&str) -> Field { Optional_(Name, Primitive("boolean")) }

fn Number_(Name:&str) -> Field { Field_(Name, Primitive("number")) }

fn Optional_Number(Name:&str) -> Field { Optional_(Name, Primitive("number")) }

fn Opaque(Name:&str) -> Field { Field_(Name, Primitive("json")) }

fn Optional_Opaque(Name:&str) -> Field { Optional_(Name, Primitive("json")) }

fn Aliased(mut Field:Field, Aliases:&[&str]) -> Field {

	Field.Alias = Aliases.iter().map(|Alias| (*Alias).to_string()).collect();

	Field
}

fn Strings(Name:&str) -> Field { Field_(Name, Array_Of(Primitive("string"))) }

fn Optional_Strings(Name:&str) -> Field {

	Optional_(Name, Array_Of(Primitive("string")))
}

fn Pin_Upstream(File:&str, Name:&str) -> Pin {

	Pin {
		Kind:String::from("upstream-type"),

		File:File.to_string(),

		Name:Name.to_string(),

		Anchor:String::new(),
	}
}

fn Pin_Rust_DTO(File:&str) -> Pin {

	Pin {
		Kind:String::from("rust-dto"),

		File:File.to_string(),

		Name:String::new(),

		Anchor:String::new(),
	}
}

fn Struct_Def(
	Name:&str,

	Contract:&str,

	Doc:&str,

	Pins:Vec<Pin>,

	Fields:Vec<Field>,
) -> Type_Def {

	Type_Def {
		Name:Name.to_string(),

		Contract:Contract.to_string(),

		Kind:String::from("struct"),

		Doc:Doc.to_string(),

		Pins,

		Fields,

		Items:Vec::new(),
	}
}

/// The authored remaining-family schema slice, in render order.
pub fn Types() -> Vec<Type_Def> {

	vec![
		// ── Terminal ──────────────────────────────────────────────────────
		Struct_Def(
			"TerminalLaunchConfiguration",

			"Terminal",

			"Upstream TerminalLaunchConfig: the options passed with $createTerminal. Complex unions (shellArgs, cwd, env, icon, location) stay opaque JSON; every scalar keeps its upstream type and optionality.",

			vec![Pin_Upstream(Protocol, "TerminalLaunchConfig")],

			vec![
				Optional_Text("name"),

				Optional_Text("shellPath"),

				Optional_Opaque("shellArgs"),

				Optional_Opaque("cwd"),

				Optional_Opaque("env"),

				Optional_Opaque("icon"),

				Optional_Text("color"),

				Optional_Text("initialText"),

				Optional_Flag("waitOnExit"),

				Optional_Flag("strictEnv"),

				Optional_Flag("hideFromUser"),

				Optional_Flag("isExtensionCustomPtyTerminal"),

				Optional_Flag("forceShellIntegration"),

				Optional_Flag("isFeatureTerminal"),

				Optional_Flag("isRemoteResolverTerminal"),

				Optional_Flag("isExtensionOwnedTerminal"),

				Optional_Flag("useShellEnvironment"),

				Optional_Opaque("location"),

				Optional_Flag("isTransient"),

				Optional_Text("shellIntegrationNonce"),

				Optional_Text("titleTemplate"),
			],
		),

		Struct_Def(
			"ITerminalDimensionsDTO",

			"Terminal",

			"Upstream ITerminalDimensionsDto: terminal columns and rows.",

			vec![Pin_Upstream(Protocol, "ITerminalDimensionsDto")],

			vec![Number_("columns"), Number_("rows")],
		),

		Struct_Def(
			"ITerminalLinkDTO",

			"Terminal",

			"Upstream ITerminalLinkDto: one terminal link.",

			vec![Pin_Upstream(Protocol, "ITerminalLinkDto")],

			vec![
				Number_("id"),

				Number_("startIndex"),

				Number_("length"),

				Optional_Text("label"),
			],
		),

		Struct_Def(
			"ITerminalQuickFixTerminalCommandDTO",

			"Terminal",

			"Upstream ITerminalQuickFixTerminalCommandDto: a quick-fix terminal command.",

			vec![Pin_Upstream(Protocol, "ITerminalQuickFixTerminalCommandDto")],

			vec![Text("terminalCommand"), Optional_Flag("shouldExecute")],
		),

		Struct_Def(
			"ITerminalCommandDTO",

			"Terminal",

			"Upstream ITerminalCommandDto: a finished terminal command (all four fields are declared required but may carry undefined).",

			vec![Pin_Upstream(Protocol, "ITerminalCommandDto")],

			vec![
				Opaque("commandLine"),

				Opaque("cwd"),

				Opaque("exitCode"),

				Opaque("output"),
			],
		),

		Struct_Def(
			"ITerminalCompletionContextDTO",

			"Terminal",

			"Upstream ITerminalCompletionContextDto: command line and cursor index for completion.",

			vec![Pin_Upstream(Protocol, "ITerminalCompletionContextDto")],

			vec![Text("commandLine"), Number_("cursorIndex")],
		),

		// ── Task ──────────────────────────────────────────────────────────
		Struct_Def(
			"ITaskPresentationOptionsDTO",

			"Task",

			"Upstream ITaskPresentationOptionsDTO: task terminal presentation options.",

			vec![Pin_Upstream(Tasks_Source, "ITaskPresentationOptionsDTO")],

			vec![
				Optional_Number("reveal"),

				Optional_Flag("echo"),

				Optional_Flag("focus"),

				Optional_Number("panel"),

				Optional_Flag("showReuseMessage"),

				Optional_Flag("clear"),

				Optional_Text("group"),

				Optional_Flag("close"),
			],
		),

		Struct_Def(
			"ITaskSourceDTO",

			"Task",

			"Upstream ITaskSourceDTO: the task source descriptor.",

			vec![Pin_Upstream(Tasks_Source, "ITaskSourceDTO")],

			vec![
				Text("label"),

				Optional_Text("extensionId"),

				Optional_Opaque("scope"),

				Optional_Text("color"),

				Optional_Text("icon"),

				Optional_Flag("hide"),
			],
		),

		Struct_Def(
			"ITaskExecutionDTO",

			"Task",

			"Upstream ITaskExecutionDTO: execution id plus the task payload.",

			vec![Pin_Upstream(Tasks_Source, "ITaskExecutionDTO")],

			vec![Text("id"), Opaque("task")],
		),

		Struct_Def(
			"ITaskProcessStartedDTO",

			"Task",

			"Upstream ITaskProcessStartedDTO: process start notification.",

			vec![Pin_Upstream(Tasks_Source, "ITaskProcessStartedDTO")],

			vec![Text("id"), Number_("processId")],
		),

		Struct_Def(
			"ITaskProcessEndedDTO",

			"Task",

			"Upstream ITaskProcessEndedDTO: process end notification with optional exit code.",

			vec![Pin_Upstream(Tasks_Source, "ITaskProcessEndedDTO")],

			vec![Text("id"), Opaque("exitCode")],
		),

		Struct_Def(
			"ITaskFilterDTO",

			"Task",

			"Upstream ITaskFilterDTO: task filter.",

			vec![Pin_Upstream(Tasks_Source, "ITaskFilterDTO")],

			vec![Optional_Text("version"), Optional_Text("type")],
		),

		Struct_Def(
			"ITaskSystemInfoDTO",

			"Task",

			"Upstream ITaskSystemInfoDTO: task system information.",

			vec![Pin_Upstream(Tasks_Source, "ITaskSystemInfoDTO")],

			vec![Text("scheme"), Text("authority"), Text("platform")],
		),

		// ── Debug ─────────────────────────────────────────────────────────
		Struct_Def(
			"IDebugConfiguration",

			"Debug",

			"Upstream IDebugConfiguration: debug type, name and request (the upstream index signature is not a named field).",

			vec![Pin_Upstream(Protocol, "IDebugConfiguration")],

			vec![Text("type"), Text("name"), Text("request")],
		),

		Struct_Def(
			"IStartDebuggingOptions",

			"Debug",

			"Upstream IStartDebuggingOptions: options passed with $startDebugging.",

			vec![Pin_Upstream(Protocol, "IStartDebuggingOptions")],

			vec![
				Optional_Opaque("parentSessionID"),

				Optional_Flag("lifecycleManagedByParent"),

				Optional_Opaque("repl"),

				Optional_Flag("noDebug"),

				Optional_Flag("compact"),

				Optional_Flag("suppressDebugToolbar"),

				Optional_Flag("suppressDebugStatusbar"),

				Optional_Flag("suppressDebugView"),

				Optional_Flag("suppressSaveBeforeStart"),

				Optional_Opaque("testRun"),
			],
		),

		Struct_Def(
			"IDebugSessionFullDTO",

			"Debug",

			"Upstream IDebugSessionFullDto: full debug session description.",

			vec![Pin_Upstream(Protocol, "IDebugSessionFullDto")],

			vec![
				Opaque("id"),

				Text("type"),

				Text("name"),

				Opaque("parent"),

				Opaque("folderUri"),

				Opaque("configuration"),
			],
		),

		// ── Notebook ──────────────────────────────────────────────────────
		Struct_Def(
			"NotebookOutputItemDTO",

			"Notebook",

			"Upstream NotebookOutputItemDto: one output item with mime type and bytes.",

			vec![Pin_Upstream(Protocol, "NotebookOutputItemDto")],

			vec![Text("mime"), Opaque("valueBytes")],
		),

		Struct_Def(
			"NotebookOutputDTO",

			"Notebook",

			"Upstream NotebookOutputDto: one notebook output.",

			vec![Pin_Upstream(Protocol, "NotebookOutputDto")],

			vec![
				Field_("items", Array_Of(Reference("NotebookOutputItemDto"))),

				Text("outputId"),

				Optional_Opaque("metadata"),
			],
		),

		Struct_Def(
			"NotebookCellDataDTO",

			"Notebook",

			"Upstream NotebookCellDataDto: serialized cell data.",

			vec![Pin_Upstream(Protocol, "NotebookCellDataDto")],

			vec![
				Text("source"),

				Text("language"),

				Opaque("mime"),

				Opaque("cellKind"),

				Field_("outputs", Array_Of(Reference("NotebookOutputDto"))),

				Optional_Opaque("metadata"),

				Optional_Opaque("internalMetadata"),
			],
		),

		Struct_Def(
			"NotebookDataDTO",

			"Notebook",

			"Upstream NotebookDataDto: serialized notebook cells and metadata.",

			vec![Pin_Upstream(Protocol, "NotebookDataDto")],

			vec![
				Field_("cells", Array_Of(Reference("NotebookCellDataDto"))),

				Opaque("metadata"),
			],
		),

		Struct_Def(
			"NotebookCellDTO",

			"Notebook",

			"Upstream NotebookCellDto: live notebook cell description.",

			vec![Pin_Upstream(Protocol, "NotebookCellDto")],

			vec![
				Number_("handle"),

				Opaque("uri"),

				Text("eol"),

				Opaque("source"),

				Text("language"),

				Optional_Text("mime"),

				Opaque("cellKind"),

				Field_("outputs", Array_Of(Reference("NotebookOutputDto"))),

				Optional_Opaque("metadata"),

				Optional_Opaque("internalMetadata"),
			],
		),

		// ── Comments ──────────────────────────────────────────────────────
		Struct_Def(
			"CommentProviderFeatures",

			"Comments",

			"Upstream CommentProviderFeatures: optional comment controller features.",

			vec![Pin_Upstream(Protocol, "CommentProviderFeatures")],

			vec![
				Optional_Opaque("reactionGroup"),

				Optional_Flag("reactionHandler"),

				Optional_Opaque("options"),
			],
		),

		Struct_Def(
			"CommentChanges",

			"Comments",

			"Upstream CommentChanges: one comment's changed fields.",

			vec![Pin_Upstream(Protocol, "CommentChanges")],

			vec![
				Number_("uniqueIdInThread"),

				Opaque("body"),

				Text("userName"),

				Optional_Opaque("userIconPath"),

				Optional_Text("contextValue"),

				Optional_Opaque("commentReactions"),

				Optional_Text("label"),

				Optional_Opaque("mode"),

				Optional_Opaque("state"),

				Optional_Text("timestamp"),
			],
		),

		// ── Webview / custom editors ──────────────────────────────────────
		Struct_Def(
			"WebviewInputDTO",

			"Webview",

			"Upstream WebviewInputDto: webview editor input kind and view type.",

			vec![Pin_Upstream(Protocol, "WebviewInputDto")],

			vec![Opaque("kind"), Text("viewType")],
		),

		Struct_Def(
			"WebviewPanelShowOptions",

			"Webview",

			"Upstream WebviewPanelShowOptions: panel show options.",

			vec![Pin_Upstream(Protocol, "WebviewPanelShowOptions")],

			vec![Optional_Opaque("viewColumn"), Optional_Flag("preserveFocus")],
		),

		Struct_Def(
			"WebviewExtensionDescription",

			"Webview",

			"Upstream WebviewExtensionDescription: owning extension id and location.",

			vec![Pin_Upstream(Protocol, "WebviewExtensionDescription")],

			vec![Opaque("id"), Opaque("location")],
		),

		Struct_Def(
			"IWebviewPortMapping",

			"Webview",

			"Upstream IWebviewPortMapping: webview-to-extension-host port mapping.",

			vec![Pin_Upstream(Protocol, "IWebviewPortMapping")],

			vec![Number_("webviewPort"), Number_("extensionHostPort")],
		),

		Struct_Def(
			"IWebviewContentOptions",

			"Webview",

			"Upstream IWebviewContentOptions: webview content and security options.",

			vec![Pin_Upstream(Protocol, "IWebviewContentOptions")],

			vec![
				Optional_Flag("enableScripts"),

				Optional_Flag("enableForms"),

				Optional_Opaque("enableCommandUris"),

				Optional_Opaque("localResourceRoots"),

				Optional_Opaque("portMapping"),
			],
		),

		Struct_Def(
			"IWebviewPanelOptions",

			"Webview",

			"Upstream IWebviewPanelOptions: panel options.",

			vec![Pin_Upstream(Protocol, "IWebviewPanelOptions")],

			vec![
				Optional_Flag("enableFindWidget"),

				Optional_Flag("retainContextWhenHidden"),
			],
		),

		Struct_Def(
			"CustomEditorProviderCapabilities",

			"Webview",

			"Upstream CustomEditorProviderCapabilities: custom editor capability flags.",

			vec![Pin_Upstream(Protocol, "CustomEditorProviderCapabilities")],

			vec![
				Optional_Flag("supportsMove"),

				Optional_Flag("supportsNavigation"),

				Optional_Flag("supportsOutline"),

				Optional_Flag("supportsInlineDiff"),

				Optional_Flag("supportsSideBySideDiff"),
			],
		),

		Struct_Def(
			"CustomEditorDiffInitData",

			"Webview",

			"Upstream CustomEditorDiffInitData: custom editor diff initial data.",

			vec![Pin_Upstream(Protocol, "CustomEditorDiffInitData")],

			vec![
				Text("title"),

				Field_("contentOptions", Reference("IWebviewContentOptions")),

				Field_("options", Reference("IWebviewPanelOptions")),

				Flag("active"),
			],
		),

		Struct_Def(
			"IWebviewInitData",

			"Webview",

			"Upstream IWebviewInitData: webview panel initial data.",

			vec![Pin_Upstream(Protocol, "IWebviewInitData")],

			vec![
				Text("title"),

				Field_("webviewOptions", Reference("IWebviewContentOptions")),

				Field_("panelOptions", Reference("IWebviewPanelOptions")),

				Flag("serializeBuffersForPostMessage"),
			],
		),

		Struct_Def(
			"WebviewContentOptionsDTO",

			"Webview",

			"Common Webview::DTO::Struct: camelCase webview content options emitted by the workbench (enableCommandUris canonical, enableCommandURIs decode alias).",

			vec![Pin_Rust_DTO(Webview_DTO)],

			vec![
				Optional_Flag("enableCommandUris"),

				Optional_Flag("enableScripts"),

				Optional_Flag("enableForms"),

				Optional_Opaque("portMapping"),

				Optional_Opaque("localResourceRoots"),
			],
		),

		// ── Authentication / secrets ──────────────────────────────────────
		Struct_Def(
			"AuthenticationForceNewSessionOptions",

			"Authentication",

			"Upstream AuthenticationForceNewSessionOptions.",

			vec![Pin_Upstream(
				Protocol,

				"AuthenticationForceNewSessionOptions",
			)],

			vec![Optional_Text("detail"), Optional_Opaque("sessionToRecreate")],
		),

		Struct_Def(
			"AuthenticationInteractiveOptions",

			"Authentication",

			"Upstream AuthenticationInteractiveOptions.",

			vec![Pin_Upstream(Protocol, "AuthenticationInteractiveOptions")],

			vec![
				Optional_Text("detail"),

				Optional_Opaque("learnMore"),

				Optional_Opaque("sessionToRecreate"),
			],
		),

		Struct_Def(
			"IRegisterAuthenticationProviderDetails",

			"Authentication",

			"Upstream IRegisterAuthenticationProviderDetails: provider registration.",

			vec![Pin_Upstream(
				Protocol,

				"IRegisterAuthenticationProviderDetails",
			)],

			vec![
				Text("id"),

				Text("label"),

				Flag("supportsMultipleAccounts"),

				Optional_Opaque("supportedAuthorizationServers"),

				Optional_Flag("supportsChallenges"),

				Optional_Opaque("resourceServer"),
			],
		),

		Struct_Def(
			"IMCPAuthenticationOptions",

			"Authentication",

			"Upstream IMcpAuthenticationOptions: MCP token acquisition options.",

			vec![Pin_Upstream(Protocol, "IMcpAuthenticationOptions")],

			vec![
				Optional_Flag("errorOnUserInteraction"),

				Optional_Flag("forceNewRegistration"),

				Optional_Text("clientId"),
			],
		),

		Struct_Def(
			"IAuthMetadataSource",

			"Authentication",

			"Upstream IAuthMetadataSource: which metadata source authenticated a resource.",

			vec![Pin_Upstream(Protocol, "IAuthMetadataSource")],

			vec![
				Opaque("resourceMetadataSource"),

				Opaque("serverMetadataSource"),
			],
		),

		// ── Telemetry ─────────────────────────────────────────────────────
		Struct_Def(
			"TelemetryConfigurationDTO",

			"Telemetry",

			"Common Environment::Values::DTO::TelemetryConfiguration::DTOTelemetryConfigurationRow: telemetry enablement and user control flags.",

			vec![Pin_Rust_DTO(Telemetry_DTO)],

			vec![Flag("isEnabled"), Flag("isUserControlled")],
		),

		// ── TreeView ──────────────────────────────────────────────────────
		Struct_Def(
			"ITreeItemLabel",

			"TreeView",

			"Upstream ITreeItemLabel: tree item label with optional highlights.",

			vec![Pin_Upstream(Views_Source, "ITreeItemLabel")],

			vec![Opaque("label"), Optional_Opaque("highlights")],
		),

		Struct_Def(
			"ITreeItemCheckboxState",

			"TreeView",

			"Upstream ITreeItemCheckboxState: tree item checkbox state.",

			vec![Pin_Upstream(Views_Source, "ITreeItemCheckboxState")],

			vec![
				Flag("isChecked"),

				Optional_Text("tooltip"),

				Optional_Opaque("accessibilityInformation"),
			],
		),

		Struct_Def(
			"ITreeChildrenErrorDTO",

			"TreeView",

			"Upstream ITreeChildrenErrorDto: error while fetching children of a tree item.",

			vec![Pin_Upstream(Protocol, "ITreeChildrenErrorDto")],

			vec![Number_("index"), Text("message")],
		),

		Struct_Def(
			"TreeViewOptionsDTO",

			"TreeView",

				"Common TreeView::DTO::Options::DTOOptionsRow: tree view registration options.",

			vec![Pin_Rust_DTO(TreeView_Options_DTO)],

			vec![
				Flag("canSelectMany"),

				Flag("hasHandleDrag"),

				Flag("hasHandleDrop"),
			],
		),

		// ── Output ────────────────────────────────────────────────────────
		Struct_Def(
			"OutputCreateDTO",

			"Output",

			"sky://output/create payload: canonical { id, name }; decoders accept legacy handle/channel for id and label for name.",

			Vec::new(),

			vec![
				Aliased(Text("id"), &["handle", "channel"]),

				Aliased(Text("name"), &["label"]),
			],
		),

		Struct_Def(
			"OutputAppendDTO",

			"Output",

			"sky://output/append payload: canonical { channel, value }; decoders accept legacy text for value and name/handle for channel.",

			Vec::new(),

			vec![
				Aliased(Text("channel"), &["name", "handle"]),

				Aliased(Text("value"), &["text"]),
			],
		),

		Struct_Def(
			"OutputReplaceDTO",

			"Output",

			"sky://output/replace payload: canonical { channel, value }; decoders accept legacy text for value and name/handle for channel.",

			Vec::new(),

			vec![
				Aliased(Text("channel"), &["name", "handle"]),

				Aliased(Text("value"), &["text"]),
			],
		),

		Struct_Def(
			"OutputClearDTO",

			"Output",

			"sky://output/clear payload: { channel }; decoders accept legacy name/handle.",

			Vec::new(),

			vec![Aliased(Text("channel"), &["name", "handle"])],
		),

		Struct_Def(
			"OutputShowDTO",

			"Output",

			"sky://output/show payload: canonical { channel } with optional preserveFocus (CreateEffect reveal) and visible (legacy hide-on-show relay); absent options are omitted.",

			Vec::new(),

			vec![
				Aliased(Text("channel"), &["name", "handle", "id"]),

				Optional_Flag("preserveFocus"),

				Optional_Flag("visible"),
			],
		),

		Struct_Def(
			"OutputHideDTO",

			"Output",

			"sky://output/hide payload: { channel }; decoders accept legacy name/handle.",

			Vec::new(),

			vec![Aliased(Text("channel"), &["name", "handle"])],
		),

		Struct_Def(
			"OutputDisposeDTO",

			"Output",

			"sky://output/dispose payload: { channel }; decoders accept legacy name/handle.",

			Vec::new(),

			vec![Aliased(Text("channel"), &["name", "handle"])],
		),

		// ── Configuration ─────────────────────────────────────────────────
		Struct_Def(
			"ITextEditorConfigurationUpdate",

			"Configuration",

			"Upstream ITextEditorConfigurationUpdate: per-editor configuration update.",

			vec![Pin_Upstream(Protocol, "ITextEditorConfigurationUpdate")],

			vec![
				Optional_Opaque("tabSize"),

				Optional_Opaque("indentSize"),

				Optional_Opaque("insertSpaces"),

				Optional_Opaque("cursorStyle"),

				Optional_Opaque("lineNumbers"),
			],
		),

		Struct_Def(
			"IResolvedTextEditorConfiguration",

			"Configuration",

			"Upstream IResolvedTextEditorConfiguration: resolved editor configuration.",

			vec![Pin_Upstream(Protocol, "IResolvedTextEditorConfiguration")],

			vec![
				Number_("tabSize"),

				Number_("indentSize"),

				Opaque("originalIndentSize"),

				Flag("insertSpaces"),

				Opaque("cursorStyle"),

				Opaque("lineNumbers"),
			],
		),

		// ── Workspace ─────────────────────────────────────────────────────
		Struct_Def(
			"IWorkspaceFolderLocationDTO",

			"Workspace",

			"Upstream IWorkspaceFolderLocationDto: folder uri and name.",

			vec![Pin_Upstream(Protocol, "IWorkspaceFolderLocationDto")],

			vec![Opaque("uri"), Text("name")],
		),

		Struct_Def(
			"IWorkspaceFolderLocationsDTO",

			"Workspace",

			"Upstream IWorkspaceFolderLocationsDto: one folder and its locations.",

			vec![Pin_Upstream(Protocol, "IWorkspaceFolderLocationsDto")],

			vec![
				Opaque("folder"),

				Field_(
					"locations",

					Array_Of(Reference("IWorkspaceFolderLocationDto")),
				),
			],
		),

		Struct_Def(
			"IWorkspaceEditEntryMetadataDTO",

			"Workspace",

			"Upstream IWorkspaceEditEntryMetadataDto: workspace edit entry metadata.",

			vec![Pin_Upstream(Protocol, "IWorkspaceEditEntryMetadataDto")],

			vec![
				Flag("needsConfirmation"),

				Text("label"),

				Optional_Text("description"),

				Optional_Opaque("iconPath"),
			],
		),

		// ── Chat / agents / language model ────────────────────────────────
		Struct_Def(
			"IChatDebugEventCommonDTO",

			"Chat",

			"Upstream IChatDebugEventCommonDto: common chat debug event fields.",

			vec![Pin_Upstream(Protocol, "IChatDebugEventCommonDto")],

			vec![
				Optional_Text("id"),

				Optional_Opaque("sessionResource"),

				Number_("created"),

				Optional_Text("parentEventId"),
			],
		),

		Struct_Def(
			"IChatDebugMessageSectionDTO",

			"Chat",

			"Upstream IChatDebugMessageSectionDto: named chat debug message section.",

			vec![Pin_Upstream(Protocol, "IChatDebugMessageSectionDto")],

			vec![Text("name"), Text("content")],
		),

		Struct_Def(
			"ILanguageModelChatSelectorDTO",

			"Chat",

			"Upstream ILanguageModelChatSelectorDto: language model selector.",

			vec![Pin_Upstream(Protocol, "ILanguageModelChatSelectorDto")],

			vec![
				Optional_Text("vendor"),

				Optional_Text("family"),

				Optional_Text("version"),

				Optional_Text("id"),
			],
		),

		Struct_Def(
			"IQuotaSnapshotDTO",

			"Chat",

			"Upstream IQuotaSnapshotDto: chat quota snapshot.",

			vec![Pin_Upstream(Protocol, "IQuotaSnapshotDto")],

			vec![
				Number_("percentRemaining"),

				Flag("unlimited"),

				Optional_Flag("hasQuota"),

				Optional_Number("resetAt"),

				Optional_Flag("usageBasedBilling"),

				Optional_Number("entitlement"),

				Optional_Number("quotaRemaining"),
			],
		),

		Struct_Def(
			"IRateLimitSnapshotDTO",

			"Chat",

			"Upstream IRateLimitSnapshotDto: chat rate limit snapshot.",

			vec![Pin_Upstream(Protocol, "IRateLimitSnapshotDto")],

			vec![
				Number_("percentRemaining"),

				Flag("unlimited"),

				Optional_Text("resetDate"),
			],
		),

		Struct_Def(
			"IChatSessionDTO",

			"Chat",

			"Upstream IChatSessionDto: chat session content description.",

			vec![Pin_Upstream(Protocol, "IChatSessionDto")],

			vec![
				Opaque("resource"),

				Optional_Text("title"),

				Opaque("history"),

				Flag("hasActiveResponseCallback"),

				Flag("hasRequestHandler"),

				Flag("hasForkHandler"),

				Flag("supportsInterruption"),

				Optional_Opaque("options"),
			],
		),

		Struct_Def(
			"IChatNewSessionRequestDTO",

			"Chat",

			"Upstream IChatNewSessionRequestDto: new chat session request.",

			vec![Pin_Upstream(Protocol, "IChatNewSessionRequestDto")],

			vec![
				Text("prompt"),

				Optional_Text("command"),

				Optional_Opaque("initialSessionOptions"),
			],
		),

		Struct_Def(
			"ChatSessionContentContextDTO",

			"Chat",

			"Upstream ChatSessionContentContextDto: chat session content context.",

			vec![Pin_Upstream(Protocol, "ChatSessionContentContextDto")],

			vec![Optional_Opaque("initialSessionOptions")],
		),

		// ── Testing ───────────────────────────────────────────────────────
		Struct_Def(
			"ITestRunProfile",

			"Testing",

			"Upstream ITestRunProfile: a test controller run profile.",

			vec![Pin_Upstream(Testing_Source, "ITestRunProfile")],

			vec![
				Text("controllerId"),

				Number_("profileId"),

				Text("label"),

				Opaque("group"),

				Flag("isDefault"),

				Opaque("tag"),

				Flag("hasConfigurationHandler"),

				Flag("supportsContinuousRun"),
			],
		),

		Struct_Def(
			"ITestRunProfileReference",

			"Testing",

			"Upstream ITestRunProfileReference: reference to a test run profile.",

			vec![Pin_Upstream(Testing_Source, "ITestRunProfileReference")],

			vec![Text("controllerId"), Number_("profileId"), Opaque("group")],
		),

		Struct_Def(
			"ITestControllerPatch",

			"Testing",

			"Upstream ITestControllerPatch: partial test controller update.",

			vec![Pin_Upstream(Protocol, "ITestControllerPatch")],

			vec![Optional_Text("label"), Optional_Opaque("capabilities")],
		),

		Struct_Def(
			"ExtensionRunTestsRequest",

			"Testing",

			"Upstream ExtensionRunTestsRequest: extension-initiated test run request.",

			vec![Pin_Upstream(Testing_Source, "ExtensionRunTestsRequest")],

			vec![
				Text("id"),

				Opaque("include"),

				Opaque("exclude"),

				Text("controllerId"),

				Optional_Opaque("profile"),

				Flag("persist"),

				Flag("preserveFocus"),

				Flag("continuous"),
			],
		),
	]
}

/// Families authored by this slice, in declaration order.
pub fn Families() -> Vec<&'static str> {

	vec![
		"Terminal",

		"Task",

		"Debug",

		"Notebook",

		"Comments",

		"Webview",

		"Authentication",

		"Telemetry",

		"TreeView",

		"Output",

		"Configuration",

		"Workspace",

		"Chat",

		"Testing",
	]
}
