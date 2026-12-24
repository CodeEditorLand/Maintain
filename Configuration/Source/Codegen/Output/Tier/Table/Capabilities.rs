//! # Codegen::Output::Tier::Table::Capabilities: the declared tier capabilities
//!
//! ## Contract
//!
//! - `Const`: the declared capabilities, in the order both mirrors list them.

/// The declared capabilities, in the order both mirrors list them.
pub const Const:&[Struct] = &[
	Struct {
		Default:"gRPC",

		Name:"RemoteProcedureCall",

		Values:&["gRPC", "SharedMemory"],
	},
	Struct {
		Default:"HandRolled",

		Name:"HTTPProxy",

		Values:&["HandRolled", "Hyper"],
	},
	Struct {
		Default:"Standard",

		Name:"Logger",

		Values:&["Standard", "Ring"],
	},
	Struct {
		Default:"Layer2",

		Name:"FileSystem",

		Values:&["Layer2", "Layer3", "Layer4"],
	},
	Struct {
		Default:"Layer3",

		Name:"FindFiles",

		Values:&["Layer3", "Layer4"],
	},
	Struct {
		Default:"JavaScript",

		Name:"Glob",

		Values:&["JavaScript", "Native"],
	},
	Struct {
		Default:"Layer4",

		Name:"FileWatcher",

		Values:&["Stub", "Layer4"],
	},
	Struct {
		Default:"Embedded",

		Name:"SchemeAssets",

		Values:&["Embedded", "FileSystem", "Hybrid"],
	},
	Struct {
		Default:"Cache",

		Name:"Configuration",

		Values:&["Cache", "Eager"],
	},
	Struct {
		Default:"Full",

		Name:"Diagnostics",

		Values:&["Full", "Delta"],
	},
	Struct {
		Default:"Layer3",

		Name:"Clipboard",

		Values:&["Layer3", "Layer4", "Layer5"],
	},
	Struct {
		Default:"Layer3",

		Name:"OpenExternal",

		Values:&["Layer3", "Layer4"],
	},
	Struct {
		Default:"Full",

		Name:"DocumentMirror",

		Values:&["Full", "Lazy"],
	},
	Struct {
		Default:"Parallel8",

		Name:"ExtensionActivation",

		Values:&["Sequential", "Parallel4", "Parallel8", "Parallel16"],
	},
	Struct {
		Default:"Sequential",

		Name:"ExtensionScan",

		Values:&["Sequential", "Parallel"],
	},
	Struct {
		Default:"Simple",

		Name:"ModuleCache",

		Values:&["Off", "Simple", "Shared"],
	},
	Struct {
		Default:"Synchronous",

		Name:"Telemetry",

		Values:&["Synchronous", "Batched", "Off"],
	},
	Struct {
		Default:"Mountain",

		Name:"IPC",

		Values:&["Mountain", "NodeDeferred", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"Terminal",

		Values:&["Mountain", "Node"],
	},
	Struct { Default:"Mountain", Name:"SCM", Values:&["Mountain", "Node"] },
	Struct {
		Default:"Mountain",

		Name:"Debug",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"LanguageFeatures",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"Search",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"OutputChannel",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"NativeHost",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"TreeView",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"Storage",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Mountain",

		Name:"Model",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Node",

		Name:"Tasks",

		Values:&["Mountain", "Node", "WebSocket"],
	},
	Struct {
		Default:"Node",

		Name:"Auth",

		Values:&["Mountain", "Node", "WebSocket"],
	},
	Struct {
		Default:"Mountain",

		Name:"Encryption",

		Values:&["Mountain", "Node"],
	},
	Struct {
		Default:"Process",

		Name:"ExtensionHost",

		Values:&["Process", "Disabled"],
	},
	Struct {
		Default:"Disabled",

		Name:"WebSocket",

		Values:&["Disabled", "Mountain", "Mist"],
	},
];

use super::Capability::Struct;
