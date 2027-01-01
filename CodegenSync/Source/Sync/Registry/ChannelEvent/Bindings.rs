//! # CodegenSync::Sync::Registry::ChannelEvent::Bindings: the authored semantic channel-event bindings
//!
//! ## Contract
//!
//! - `Const`: the authored semantic bindings (channel → event method → Sky
//!   event variant).

/// The authored semantic bindings (channel → event method → Sky event variant).
pub const Const: &[Binding] = &[
	Binding {
		Channel: "configuration",

		Event: "onDidChangeConfiguration",

		Variant: "ConfigurationChanged",
	},
	Binding {
		Channel: "extensions",

		Event: "onDidInstallExtension",

		Variant: "ExtensionsInstalled",
	},
	Binding {
		Channel: "extensions",

		Event: "onDidUninstallExtension",

		Variant: "ExtensionsUninstalled",
	},
	Binding {
		Channel: "extensions",

		Event: "onDidInstallExtensions",

		Variant: "ExtensionsInstalled",
	},
	Binding {
		Channel: "extensions",

		Event: "onInstallExtension",

		Variant: "ExtensionsInstalled",
	},
	Binding {
		Channel: "extensions",

		Event: "onUninstallExtension",

		Variant: "ExtensionsUninstalled",
	},
	Binding { Channel: "file", Event: "fileChange", Variant: "VFSFileChange" },
	Binding {
		Channel: "lifecycle",

		Event: "onDidChangePhase",

		Variant: "LifecyclePhaseChanged",
	},
	Binding {
		Channel: "lifecycle",

		Event: "onWillShutdown",

		Variant: "LifecycleWillShutdown",
	},
	Binding {
		Channel: "localFilesystem",

		Event: "fileChange",

		Variant: "VFSFileChange",
	},
	Binding {
		Channel: "localPty",

		Event: "onProcessData",

		Variant: "TerminalData",
	},
	Binding {
		Channel: "localPty",

		Event: "onProcessExit",

		Variant: "TerminalExit",
	},
	Binding {
		Channel: "localPty",

		Event: "onProcessReady",

		Variant: "TerminalCreate",
	},
	Binding {
		Channel: "localPty",

		Event: "onDidChangeProperty",

		Variant: "TerminalPropertyChanged",
	},
	Binding {
		Channel: "localPty",

		Event: "onProcessReplay",

		Variant: "TerminalReplay",
	},
	Binding {
		Channel: "storage",

		Event: "onDidChangeStorage",

		Variant: "StorageChanged",
	},
	Binding {
		Channel: "terminal",

		Event: "onTerminalCreate",

		Variant: "TerminalCreate",
	},
	Binding {
		Channel: "terminal",

		Event: "onTerminalData",

		Variant: "TerminalData",
	},
	Binding {
		Channel: "terminal",

		Event: "onTerminalExit",

		Variant: "TerminalExit",
	},
	Binding {
		Channel: "workspaces",

		Event: "onDidChangeWorkspaceFolders",

		Variant: "WorkSpacesChanged",
	},
];

use super::Binding::ChannelEventBinding as Binding;
