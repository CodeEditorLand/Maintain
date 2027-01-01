//! # CodegenMainThreadProtocol::MainThreadProtocol::Policy: typed authored MainThread protocol policy
//!
//! ## Contract
//!
//! - `Authored` is the single owner of the non-inferable MainThread protocol
//!   policy previously authored as the Cocoon protocol policy document: the SCM
//!   surface selection, ambiguous bare-name set, wire overrides, legacy wire
//!   rows, ownership exceptions, refresh routes, raw method contracts and
//!   reviewed payload mappings.
//! - The typed rows preserve every policy field and validation rule:
//!   `GuardSetting` and `ProviderIDOwnerSetting` distinguish an omitted row
//!   (derive from the owner) from an explicit null (suppress the value), and
//!   `PayloadKind` keeps the reviewed object field indices, chat buffer
//!   argument index and show-text-document derivation explicit.
//! - `Path` is the provenance label emitted in generated contracts, policy
//!   validation errors and derived redb rows.
//! - `MUST NOT` duplicate the policy in JSON, a table or a second module:
//!   generator, inference, validator and tests read this typed owner only.
//!
//! ## Limits
//!
//! - Data only: wire derivation, payload validation and ownership inference
//!   live in the generator and inference owner.

/// Provenance path of the typed authored policy relative to the Land root.
pub const Path: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs";

/// Policy schema tag.
pub const Schema: &str = "Land.MainThreadProtocolPolicy/1";

/// Rest protocol facts label.
pub const Facts: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// Pinned upstream protocol source.
pub const Upstream: &str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts";

/// Generator producer that consumes this policy.
pub const Generator: &str = "Maintain Codegen MainThreadProtocol";

/// Default wire-name derivation rule.
pub const DefaultWireRule: &str = "Shape-qualified explicit override wins; else $scm:<bare> for SCM surfaces; else <Shape>.<bare> for ambiguous bare names; else <bare>.";

const Override_Reason: &str = "Mountain wire name differs from the protocol method name; reviewed authored wire override in this policy.";

const Legacy_Reason: &str = "Legacy wire alias kept for compatibility; the method is no longer declared in extHost.protocol.ts.";

/// One reviewed wire-name override keyed by `Shape/Method`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireOverride {
	pub Key: &'static str,

	pub Wire: &'static str,

	pub Reason: &'static str,

	pub Provenance: Option<&'static str>,
}

/// One legacy wire alias kept for compatibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegacyWireRow {
	pub Key: &'static str,

	pub Wire: &'static str,

	pub Reason: &'static str,
}

/// One explicit ownership guard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardValue {
	pub Condition: &'static str,

	pub YieldTo: &'static str,
}

/// Guard policy: derive from the owner, explicit null, or an authored guard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardSetting {
	Default,

	Null,

	Guard(GuardValue),
}

/// One explicit provider id owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderIDOwnerValue {
	pub Namespace: &'static str,

	pub MintedBy: &'static str,

	pub Key: &'static str,
}

/// Provider id owner policy: derive from the owner, explicit null, or authored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderIDOwnerSetting {
	Default,

	Null,

	Owner(ProviderIDOwnerValue),
}

/// One authored ownership exception keyed by `Shape/Method`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnershipException {
	pub Key: &'static str,

	pub Owner: &'static str,

	pub Reason: &'static str,

	pub SideEffect: Option<&'static str>,

	pub Origin: Option<&'static str>,

	pub ObjectKey: Option<&'static str>,

	pub Guard: GuardSetting,

	pub ProviderIDOwner: ProviderIDOwnerSetting,
}

/// One authored refresh route for an event-like method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefreshRoute {
	pub Key: &'static str,

	pub Feature: &'static str,

	pub SkyChannel: &'static str,

	pub MountainEffect: &'static str,

	pub Reason: &'static str,
}

/// One authored shape-less raw method contract keyed by bare method name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawMethodContract {
	pub Name: &'static str,

	pub Owner: &'static str,

	pub Reason: &'static str,

	pub RawRelay: bool,

	pub MountainForward: bool,

	pub StockReply: &'static str,

	pub MountainReply: &'static str,

	pub RequiresReplyRouting: bool,

	pub EventForwarding: &'static str,

	pub SideEffect: &'static str,

	pub Guard: GuardSetting,

	pub Origin: &'static str,
}

/// Reviewed payload mapping shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadKind {
	Positional,

	Object(&'static [(&'static str, usize)]),

	ShowTextDocument,

	ChatBuffers(usize),
}

/// One reviewed payload mapping keyed by bare or shape-qualified method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayloadShape {
	pub Method: &'static str,

	pub Kind: PayloadKind,

	pub Legacy: bool,

	pub AliasOf: &'static str,

	pub AllowOutOfRangeArguments: bool,

	pub Reason: &'static str,

	pub Provenance: Option<&'static str>,
}

/// Wire-name derivation policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireDerivation {
	pub SCMSurfaces: &'static [&'static str],

	pub AmbiguousNames: &'static [&'static str],

	pub WireOverrides: &'static [WireOverride],

	pub LegacyWireRows: &'static [LegacyWireRow],

	pub DefaultRule: &'static str,
}

/// Ownership policy: authored exceptions only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ownership {
	pub Exceptions: &'static [OwnershipException],

	pub RefreshRoutes: &'static [RefreshRoute],

	pub RawMethodContracts: &'static [RawMethodContract],
}

/// Complete typed MainThread protocol policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MainThreadProtocolPolicy {
	pub WireDerivation: WireDerivation,

	pub Ownership: Ownership,

	pub PayloadShapes: &'static [PayloadShape],
}

impl MainThreadProtocolPolicy {
	/// Find one reviewed wire override by `Shape/Method`.
	pub fn WireOverride(&self, Key: &str) -> Option<&WireOverride> {
		self.WireDerivation.WireOverrides.iter().find(|Row| Row.Key == Key)
	}

	/// Find one legacy wire row by `Shape/Method`.
	pub fn LegacyWireRow(&self, Key: &str) -> Option<&LegacyWireRow> {
		self.WireDerivation.LegacyWireRows.iter().find(|Row| Row.Key == Key)
	}

	/// Find one authored ownership exception by `Shape/Method`.
	pub fn OwnershipException(&self, Key: &str) -> Option<&OwnershipException> {
		self.Ownership.Exceptions.iter().find(|Row| Row.Key == Key)
	}

	/// Find one authored refresh route by `Shape/Method`.
	pub fn RefreshRoute(&self, Key: &str) -> Option<&RefreshRoute> {
		self.Ownership.RefreshRoutes.iter().find(|Row| Row.Key == Key)
	}

	/// Find one authored raw method contract by bare method name.
	pub fn RawMethodContract(&self, Name: &str) -> Option<&RawMethodContract> {
		self.Ownership.RawMethodContracts.iter().find(|Row| Row.Name == Name)
	}

	/// Find one reviewed payload mapping by method key.
	pub fn PayloadShape(&self, Method: &str) -> Option<&PayloadShape> {
		self.PayloadShapes.iter().find(|Row| Row.Method == Method)
	}
}

/// The single authored MainThread protocol policy.
pub static Authored: MainThreadProtocolPolicy = MainThreadProtocolPolicy {
	WireDerivation: WireDerivation {
		SCMSurfaces: &["MainThreadSCMShape", "MainThreadQuickDiffShape"],

		AmbiguousNames: &[
			"show",
			"dispose",
			"reveal",
			"register",
			"close",
			"update",
			"clear",
			"refresh",
			"postMessage",
			"setHtml",
			"setOptions",
			"setTitle",
			"setMessage",
			"setBadge",
		],

		WireOverrides: &[
			WireOverride {
				Key: "MainThreadConfigurationShape/$removeConfigurationOption",

				Wire: "Configuration.Update",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadConfigurationShape/$updateConfigurationOption",

				Wire: "Configuration.Update",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadDiaglogsShape/$showOpenDialog",

				Wire: "UserInterface.ShowOpenDialog",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadDiaglogsShape/$showSaveDialog",

				Wire: "UserInterface.ShowSaveDialog",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$copy",

				Wire: "fs.copy",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$delete",

				Wire: "fs.delete",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$mkdir",

				Wire: "fs.createDir",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$readFile",

				Wire: "fs.readFile",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$readdir",

				Wire: "fs.readdir",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$rename",

				Wire: "fs.rename",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$stat",

				Wire: "fs.stat",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$unregisterProvider",

				Wire: "unregisterFileSystemProvider",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadFileSystemShape/$writeFile",

				Wire: "fs.writeFile",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadOutputServiceShape/$close",

				Wire: "output.dispose",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadOutputServiceShape/$dispose",

				Wire: "output.dispose",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadOutputServiceShape/$register",

				Wire: "output.create",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadOutputServiceShape/$reveal",

				Wire: "output.show",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadOutputServiceShape/$update",

				Wire: "output.replace",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$createTerminal",

				Wire: "$terminal:create",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$dispose",

				Wire: "$terminal:dispose",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$hide",

				Wire: "Terminal.Hide",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$registerProfileProvider",

				Wire: "Terminal.RegisterProfileProvider",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$sendText",

				Wire: "$terminal:sendText",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$setEnvironmentVariableCollection",

				Wire: "$terminal:setEnvironmentVariableCollection",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$show",

				Wire: "Terminal.Show",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTerminalServiceShape/$unregisterProfileProvider",

				Wire: "Terminal.UnregisterProfileProvider",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTextEditorsShape/$tryShowTextDocument",

				Wire: "showTextDocument",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$disposeTree",

				Wire: "tree.dispose",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$refresh",

				Wire: "$tree:refresh",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$registerTreeViewDataProvider",

				Wire: "$tree:register",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$resolveDropFileData",

				Wire: "$tree:resolveDropFileData",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$reveal",

				Wire: "tree.reveal",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$setBadge",

				Wire: "$tree:setBadge",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$setMessage",

				Wire: "$tree:setMessage",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadTreeViewsShape/$setTitle",

				Wire: "$tree:setTitle",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewPanelsShape/$createWebviewPanel",

				Wire: "$webview:create",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewPanelsShape/$disposeWebview",

				Wire: "webview.dispose",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewPanelsShape/$reveal",

				Wire: "webview.reveal",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewPanelsShape/$setIconPath",

				Wire: "webview.setIconPath",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewPanelsShape/$setTitle",

				Wire: "webview.setTitle",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$registerWebviewViewProvider",

				Wire: "webview.registerView",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$setWebviewViewBadge",

				Wire: "webview.setViewBadge",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$setWebviewViewDescription",

				Wire: "webview.setViewDescription",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$setWebviewViewTitle",

				Wire: "webview.setViewTitle",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$show",

				Wire: "webview.show",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewViewsShape/$unregisterWebviewViewProvider",

				Wire: "webview.unregisterView",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewsShape/$postMessage",

				Wire: "webview.postMessage",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewsShape/$setHtml",

				Wire: "webview.setHtml",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWebviewsShape/$setOptions",

				Wire: "webview.setOptions",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$isResourceTrusted",

				Wire: "Workspace.IsResourceTrusted",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$requestResourceTrust",

				Wire: "Workspace.RequestResourceTrust",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$save",

				Wire: "Workspace.Save",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$startFileSearch",

				Wire: "findFiles",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$startTextSearch",

				Wire: "findTextInFiles",

				Reason: Override_Reason,

				Provenance: None,
			},
			WireOverride {
				Key: "MainThreadWorkspaceShape/$updateWorkspaceFolders",

				Wire: "$updateWorkspaceFolders",

				Reason: Override_Reason,

				Provenance: None,
			},
		],

		LegacyWireRows: &[
			LegacyWireRow {
				Key: "MainThreadOutputServiceShape/$show",

				Wire: "output.show",

				Reason: Legacy_Reason,
			},
			LegacyWireRow {
				Key: "MainThreadQuickOpenShape/$showInputBox",

				Wire: "UserInterface.ShowInputBox",

				Reason: Legacy_Reason,
			},
			LegacyWireRow {
				Key: "MainThreadTerminalServiceShape/$resize",

				Wire: "Terminal.Resize",

				Reason: Legacy_Reason,
			},
			LegacyWireRow {
				Key: "MainThreadTextEditorsShape/$showTextDocument",

				Wire: "showTextDocument",

				Reason: Legacy_Reason,
			},
			LegacyWireRow {
				Key: "MainThreadWorkspaceShape/$saveAs",

				Wire: "Workspace.SaveAs",

				Reason: Legacy_Reason,
			},
		],

		DefaultRule: DefaultWireRule,
	},

	Ownership: Ownership {
		Exceptions: &[],

		RefreshRoutes: &[],

		RawMethodContracts: &[],
	},

	PayloadShapes: &[
		PayloadShape {
			Method: "$tryStartChatRequest",

			Kind: PayloadKind::ChatBuffers(3),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Chat streaming data parts carry VSBuffer values that JSON.stringify would flatten.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$reportResponsePart",

			Kind: PayloadKind::ChatBuffers(1),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Chat response parts carry VSBuffer values that JSON.stringify would flatten.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$readFile",

			Kind: PayloadKind::Object(&[
				("options", 1),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares only (resource); Args[1] is undefined options in the current runtime.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$stat",

			Kind: PayloadKind::Object(&[
				("options", 1),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares only (resource); Args[1] is undefined options in the current runtime.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$readdir",

			Kind: PayloadKind::Object(&[
				("options", 1),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares only (resource); Args[1] is undefined options in the current runtime.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$mkdir",

			Kind: PayloadKind::Object(&[
				("options", 1),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares only (resource); Args[1] is undefined options in the current runtime.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$delete",

			Kind: PayloadKind::Object(&[
				("options", 1),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "FileSystem methods take (uri, options); Mountain expects named fields.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$writeFile",

			Kind: PayloadKind::Object(&[
				("content", 1),
				("options", 2),
				("path", 0),
				("uri", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares (resource, content); Args[2] is undefined options in the current runtime.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$rename",

			Kind: PayloadKind::Object(&[
				("from", 0),
				("options", 2),
				("to", 1),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "FileSystem rename/copy take (source, target, options).",

			Provenance: None,
		},
		PayloadShape {
			Method: "$copy",

			Kind: PayloadKind::Object(&[
				("from", 0),
				("options", 2),
				("to", 1),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "FileSystem rename/copy take (source, target, options).",

			Provenance: None,
		},
		PayloadShape {
			Method: "$registerCommand",

			Kind: PayloadKind::Object(&[("id", 0)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Mountain reads the command id as a named field.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$unregisterCommand",

			Kind: PayloadKind::Object(&[("commandId", 0), ("id", 0)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Mountain reads the command id as a named field.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$registerProfileProvider",

			Kind: PayloadKind::Object(&[("extensionId", 1), ("providerId", 0)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Terminal profile provider registration takes (id, extensionIdentifier); Mountain reads named fields.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$unregisterProfileProvider",

			Kind: PayloadKind::Object(&[("providerId", 0)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Terminal profile provider unregistration takes (id); Mountain reads a named field.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$getCommands",

			Kind: PayloadKind::Object(&[]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Mountain expects an empty object payload.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$showMessage",

			Kind: PayloadKind::Object(&[
				("commands", 3),
				("message", 1),
				("options", 2),
				("severity", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Message service takes (severity, message, options, commands); Mountain expects named fields.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$showTextDocument",

			Kind: PayloadKind::ShowTextDocument,

			Legacy: true,

			AliasOf: "MainThreadTextEditorsShape/$tryShowTextDocument",

			AllowOutOfRangeArguments: false,

			Reason: "Legacy showTextDocument wire alias; codec derives viewColumn/position/preserveFocus from options.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$tryShowTextDocument",

			Kind: PayloadKind::ShowTextDocument,

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Text editor show derives viewColumn/position/preserveFocus from options.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$startFileSearch",

			Kind: PayloadKind::Object(&[
				("exclude", 2),
				("folder", 1),
				("include", 0),
				("maxResults", 3),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares (includeFolder, options, token); Args[3] maxResults is out of range and field names disagree with the current upstream signature. Drift tracked for the runtime owner.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$findFiles",

			Kind: PayloadKind::Object(&[
				("exclude", 2),
				("folder", 1),
				("include", 0),
				("maxResults", 3),
			]),

			Legacy: true,

			AliasOf: "MainThreadWorkspaceShape/$startFileSearch",

			AllowOutOfRangeArguments: true,

			Reason: "Preserves current RelayParameters payload layout: upstream declares (includeFolder, options, token); Args[3] maxResults is out of range and field names disagree with the current upstream signature. Drift tracked for the runtime owner.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$startTextSearch",

			Kind: PayloadKind::Object(&[
				("folder", 1),
				("options", 2),
				("pattern", 0),
			]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Workspace text search takes (pattern, folder, options).",

			Provenance: None,
		},
		PayloadShape {
			Method: "$findTextInFiles",

			Kind: PayloadKind::Object(&[
				("folder", 1),
				("options", 2),
				("pattern", 0),
			]),

			Legacy: true,

			AliasOf: "MainThreadWorkspaceShape/$startTextSearch",

			AllowOutOfRangeArguments: false,

			Reason: "Legacy findTextInFiles alias of startTextSearch.",

			Provenance: None,
		},
		PayloadShape {
			Method: "$saveAll",

			Kind: PayloadKind::Object(&[("includeUntitled", 0)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "Workspace saveAll takes (includeUntitled).",

			Provenance: None,
		},
	],
};

/// Validates one WireOverride row: Key is required.
pub fn Validate_WireOverride(Body: &WireOverride) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolWireOverride: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolWireOverride Container kind (`Body =
// WireOverride`).
Carrier::Define_Container_Kind!(
	WireOverrideKind,
	"CodegenMainThreadProtocolWireOverride",
	WireOverride,
	Columns = ["Key", "Wire", "Reason", "Provenance"],
	Validate = Validate_WireOverride
);

/// Canonical Container row for one WireOverride.
pub type WireOverrideContainer = Carrier::Row<WireOverrideKind>;

impl WireOverride {
	/// Wraps this WireOverride row as one canonical Container row.
	pub fn As_Container(&self) -> WireOverrideContainer {
		WireOverrideContainer::From_Body(
			format!("CodegenMainThreadProtocolWireOverride:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one LegacyWireRow row: Key is required.
pub fn Validate_LegacyWireRow(Body: &LegacyWireRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolLegacyWireRow: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolLegacyWireRow Container kind (`Body =
// LegacyWireRow`).
Carrier::Define_Container_Kind!(
	LegacyWireRowKind,
	"CodegenMainThreadProtocolLegacyWireRow",
	LegacyWireRow,
	Columns = ["Key", "Wire", "Reason"],
	Validate = Validate_LegacyWireRow
);

/// Canonical Container row for one LegacyWireRow.
pub type LegacyWireRowContainer = Carrier::Row<LegacyWireRowKind>;

impl LegacyWireRow {
	/// Wraps this LegacyWireRow row as one canonical Container row.
	pub fn As_Container(&self) -> LegacyWireRowContainer {
		LegacyWireRowContainer::From_Body(
			format!("CodegenMainThreadProtocolLegacyWireRow:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one GuardValue row: Condition is required.
pub fn Validate_GuardValue(Body: &GuardValue) -> Result<(), String> {
	if Body.Condition.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolGuardValue: Condition is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolGuardValue Container kind (`Body =
// GuardValue`).
Carrier::Define_Container_Kind!(
	GuardValueKind,
	"CodegenMainThreadProtocolGuardValue",
	GuardValue,
	Columns = ["Condition", "YieldTo"],
	Validate = Validate_GuardValue
);

/// Canonical Container row for one GuardValue.
pub type GuardValueContainer = Carrier::Row<GuardValueKind>;

impl GuardValue {
	/// Wraps this GuardValue row as one canonical Container row.
	pub fn As_Container(&self) -> GuardValueContainer {
		GuardValueContainer::From_Body(
			format!("CodegenMainThreadProtocolGuardValue:{}", self.Condition),
			self.clone(),
		)
	}
}

/// Validates one ProviderIDOwnerValue row: Key is required.
pub fn Validate_ProviderIDOwnerValue(
	Body: &ProviderIDOwnerValue,
) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolProviderIDOwnerValue: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolProviderIDOwnerValue Container kind (`Body
// = ProviderIDOwnerValue`).
Carrier::Define_Container_Kind!(
	ProviderIDOwnerValueKind,
	"CodegenMainThreadProtocolProviderIDOwnerValue",
	ProviderIDOwnerValue,
	Columns = ["Namespace", "MintedBy", "Key"],
	Validate = Validate_ProviderIDOwnerValue
);

/// Canonical Container row for one ProviderIDOwnerValue.
pub type ProviderIDOwnerValueContainer = Carrier::Row<ProviderIDOwnerValueKind>;

impl ProviderIDOwnerValue {
	/// Wraps this ProviderIDOwnerValue row as one canonical Container row.
	pub fn As_Container(&self) -> ProviderIDOwnerValueContainer {
		ProviderIDOwnerValueContainer::From_Body(
			format!(
				"CodegenMainThreadProtocolProviderIDOwnerValue:{}",
				self.Key
			),
			self.clone(),
		)
	}
}

/// Validates one OwnershipException row: Key is required.
pub fn Validate_OwnershipException(
	Body: &OwnershipException,
) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolOwnershipException: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolOwnershipException Container kind (`Body =
// OwnershipException`).
Carrier::Define_Container_Kind!(
	OwnershipExceptionKind,
	"CodegenMainThreadProtocolOwnershipException",
	OwnershipException,
	Columns = [
		"Key",
		"Owner",
		"Reason",
		"SideEffect",
		"Origin",
		"ObjectKey",
		"Guard",
		"ProviderIDOwner"
	],
	Validate = Validate_OwnershipException
);

/// Canonical Container row for one OwnershipException.
pub type OwnershipExceptionContainer = Carrier::Row<OwnershipExceptionKind>;

impl OwnershipException {
	/// Wraps this OwnershipException row as one canonical Container row.
	pub fn As_Container(&self) -> OwnershipExceptionContainer {
		OwnershipExceptionContainer::From_Body(
			format!("CodegenMainThreadProtocolOwnershipException:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one RefreshRoute row: Key is required.
pub fn Validate_RefreshRoute(Body: &RefreshRoute) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolRefreshRoute: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolRefreshRoute Container kind (`Body =
// RefreshRoute`).
Carrier::Define_Container_Kind!(
	RefreshRouteKind,
	"CodegenMainThreadProtocolRefreshRoute",
	RefreshRoute,
	Columns = ["Key", "Feature", "SkyChannel", "MountainEffect", "Reason"],
	Validate = Validate_RefreshRoute
);

/// Canonical Container row for one RefreshRoute.
pub type RefreshRouteContainer = Carrier::Row<RefreshRouteKind>;

impl RefreshRoute {
	/// Wraps this RefreshRoute row as one canonical Container row.
	pub fn As_Container(&self) -> RefreshRouteContainer {
		RefreshRouteContainer::From_Body(
			format!("CodegenMainThreadProtocolRefreshRoute:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one RawMethodContract row: Name is required.
pub fn Validate_RawMethodContract(
	Body: &RawMethodContract,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolRawMethodContract: Name is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolRawMethodContract Container kind (`Body =
// RawMethodContract`).
Carrier::Define_Container_Kind!(
	RawMethodContractKind,
	"CodegenMainThreadProtocolRawMethodContract",
	RawMethodContract,
	Columns = [
		"Name",
		"Owner",
		"Reason",
		"RawRelay",
		"MountainForward",
		"StockReply",
		"MountainReply",
		"RequiresReplyRouting",
		"EventForwarding",
		"SideEffect",
		"Guard",
		"Origin"
	],
	Validate = Validate_RawMethodContract
);

/// Canonical Container row for one RawMethodContract.
pub type RawMethodContractContainer = Carrier::Row<RawMethodContractKind>;

impl RawMethodContract {
	/// Wraps this RawMethodContract row as one canonical Container row.
	pub fn As_Container(&self) -> RawMethodContractContainer {
		RawMethodContractContainer::From_Body(
			format!("CodegenMainThreadProtocolRawMethodContract:{}", self.Name),
			self.clone(),
		)
	}
}

/// Validates one PayloadShape row: Method is required.
pub fn Validate_PayloadShape(Body: &PayloadShape) -> Result<(), String> {
	if Body.Method.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolPayloadShape: Method is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolPayloadShape Container kind (`Body =
// PayloadShape`).
Carrier::Define_Container_Kind!(
	PayloadShapeKind,
	"CodegenMainThreadProtocolPayloadShape",
	PayloadShape,
	Columns = [
		"Method",
		"Kind",
		"Legacy",
		"AliasOf",
		"AllowOutOfRangeArguments",
		"Reason",
		"Provenance"
	],
	Validate = Validate_PayloadShape
);

/// Canonical Container row for one PayloadShape.
pub type PayloadShapeContainer = Carrier::Row<PayloadShapeKind>;

impl PayloadShape {
	/// Wraps this PayloadShape row as one canonical Container row.
	pub fn As_Container(&self) -> PayloadShapeContainer {
		PayloadShapeContainer::From_Body(
			format!("CodegenMainThreadProtocolPayloadShape:{}", self.Method),
			self.clone(),
		)
	}
}

/// Validates one WireDerivation row: DefaultRule is required.
pub fn Validate_WireDerivation(Body: &WireDerivation) -> Result<(), String> {
	if Body.DefaultRule.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolWireDerivation: DefaultRule is required",
		));
	}

	Ok(())
}

// Canonical CodegenMainThreadProtocolWireDerivation Container kind (`Body =
// WireDerivation`).
Carrier::Define_Container_Kind!(
	WireDerivationKind,
	"CodegenMainThreadProtocolWireDerivation",
	WireDerivation,
	Columns = [
		"SCMSurfaces",
		"AmbiguousNames",
		"WireOverrides",
		"LegacyWireRows",
		"DefaultRule"
	],
	Validate = Validate_WireDerivation
);

/// Canonical Container row for one WireDerivation.
pub type WireDerivationContainer = Carrier::Row<WireDerivationKind>;

impl WireDerivation {
	/// Wraps this WireDerivation row as one canonical Container row.
	pub fn As_Container(&self) -> WireDerivationContainer {
		WireDerivationContainer::From_Body(
			format!(
				"CodegenMainThreadProtocolWireDerivation:{}",
				self.DefaultRule
			),
			self.clone(),
		)
	}
}

// Canonical CodegenMainThreadProtocolOwnership Container kind (`Body =
// Ownership`).
Carrier::Define_Container_Kind!(
	OwnershipKind,
	"CodegenMainThreadProtocolOwnership",
	Ownership,
	Columns = ["Exceptions", "RefreshRoutes", "RawMethodContracts"]
);

/// Canonical Container row for one Ownership.
pub type OwnershipContainer = Carrier::Row<OwnershipKind>;

impl Ownership {
	/// Wraps this Ownership row as one canonical Container row.
	pub fn As_Container(&self) -> OwnershipContainer {
		OwnershipContainer::From_Body(
			String::from("CodegenMainThreadProtocolOwnership"),
			self.clone(),
		)
	}
}

// Canonical CodegenMainThreadProtocolType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"CodegenMainThreadProtocolType",
	MainThreadProtocolPolicy,
	Columns = ["WireDerivation", "Ownership", "PayloadShapes"]
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl MainThreadProtocolPolicy {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			String::from("CodegenMainThreadProtocolType"),
			self.clone(),
		)
	}
}
