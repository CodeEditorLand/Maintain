//! # Codegen::Tier: one tier table, the Wind mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table through the sibling `Tier.ts` template
//!   compiled by `Compile::Template!`, write it when its bytes differ and
//!   `DryRun` is false, and return whether it changed.
//! - `MUST` refuse a capability whose default is not one of its values before
//!   rendering (mechanism: `Guard` mapped to `Enum::Manifest`).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `if !DryRun` guard).
//! - Refuses a write or comparison failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not generate a Cocoon mirror; `Mirrors` lists only Wind.
//! - Does not verify the generated TypeScript compiles.
//! - Does not check `Element` in `Render`; the parameter is currently unused.
//!
//! Because: the two mirrors were hand-kept and had drifted (`FileWatcher`
//! defaulted to `Layer4` in Cocoon and `Stub` in Wind); one table means a new
//! tier or changed default is one row.
//!
//! Implementation detail: `Capability`, `Capabilities`, `Mirrors` and `Render`
//! are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
use super::Emit;

/// The provenance producer stamped on every mirror this generator writes.
const Producer:&str = "Maintain Codegen Tier";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Tier.ts");

/// Compiled `Tier.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Tier.ts");

/// One tier-gated capability: the property name, its allowed values and the
/// default (which must be one of the values).
struct Capability {
	/// The capability name, as it appears in the generated `Tier` object.
	Name:&'static str,

	/// The allowed tier values for this capability.
	Values:&'static [&'static str],

	/// The value used when neither injected tiers nor the environment name
	/// one.
	Default:&'static str,
}

/// The declared capabilities, in the order both mirrors list them.
const Capabilities:&[Capability] = &[
	Capability {
		Default:"gRPC",

		Name:"RemoteProcedureCall",

		Values:&["gRPC", "SharedMemory"],
	},
	Capability {
		Default:"HandRolled",

		Name:"HTTPProxy",

		Values:&["HandRolled", "Hyper"],
	},
	Capability {
		Default:"Standard",

		Name:"Logger",

		Values:&["Standard", "Ring"],
	},
	Capability {
		Default:"Layer2",

		Name:"FileSystem",

		Values:&["Layer2", "Layer3", "Layer4"],
	},
	Capability {
		Default:"Layer3",

		Name:"FindFiles",

		Values:&["Layer3", "Layer4"],
	},
	Capability {
		Default:"JavaScript",

		Name:"Glob",

		Values:&["JavaScript", "Native"],
	},
	Capability {
		Default:"Layer4",

		Name:"FileWatcher",

		Values:&["Stub", "Layer4"],
	},
	Capability {
		Default:"Embedded",

		Name:"SchemeAssets",

		Values:&["Embedded", "FileSystem", "Hybrid"],
	},
	Capability {
		Default:"Cache",

		Name:"Configuration",

		Values:&["Cache", "Eager"],
	},
	Capability {
		Default:"Full",

		Name:"Diagnostics",

		Values:&["Full", "Delta"],
	},
	Capability {
		Default:"Layer3",

		Name:"Clipboard",

		Values:&["Layer3", "Layer4", "Layer5"],
	},
	Capability {
		Default:"Layer3",

		Name:"OpenExternal",

		Values:&["Layer3", "Layer4"],
	},
	Capability {
		Default:"Full",

		Name:"DocumentMirror",

		Values:&["Full", "Lazy"],
	},
	Capability {
		Default:"Parallel8",

		Name:"ExtensionActivation",

		Values:&["Sequential", "Parallel4", "Parallel8", "Parallel16"],
	},
	Capability {
		Default:"Sequential",

		Name:"ExtensionScan",

		Values:&["Sequential", "Parallel"],
	},
	Capability {
		Default:"Simple",

		Name:"ModuleCache",

		Values:&["Off", "Simple", "Shared"],
	},
	Capability {
		Default:"Synchronous",

		Name:"Telemetry",

		Values:&["Synchronous", "Batched", "Off"],
	},
	Capability {
		Default:"Mountain",

		Name:"IPC",

		Values:&["Mountain", "NodeDeferred", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"Terminal",

		Values:&["Mountain", "Node"],
	},
	Capability { Default:"Mountain", Name:"SCM", Values:&["Mountain", "Node"] },
	Capability {
		Default:"Mountain",

		Name:"Debug",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"LanguageFeatures",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"Search",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"OutputChannel",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"NativeHost",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"TreeView",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"Storage",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Mountain",

		Name:"Model",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Node",

		Name:"Tasks",

		Values:&["Mountain", "Node", "WebSocket"],
	},
	Capability {
		Default:"Node",

		Name:"Auth",

		Values:&["Mountain", "Node", "WebSocket"],
	},
	Capability {
		Default:"Mountain",

		Name:"Encryption",

		Values:&["Mountain", "Node"],
	},
	Capability {
		Default:"Process",

		Name:"ExtensionHost",

		Values:&["Process", "Disabled"],
	},
	Capability {
		Default:"Disabled",

		Name:"WebSocket",

		Values:&["Disabled", "Mountain", "Mist"],
	},
];

/// The Elements that carry a generated mirror and their target paths; only
/// Wind still reads the tier table.
const Mirrors:&[(&str, &str)] =
	&[("Wind", "Element/Wind/Source/Utility/Tier.ts")];

/// The tier-to-Cargo-feature mapping: one row per capability value that
/// enables a Cargo feature in a consumer crate (`Tier<Capability><Value>`).
pub const CargoFeatures:&[(&str, &str, &str)] = &[
	(
		"TierRemoteProcedureCall",
		"SharedMemory",
		"TierRemoteProcedureCallSharedMemory",
	),
	("TierHTTPProxy", "Hyper", "TierHTTPProxyHyper"),
	("TierLogger", "Ring", "TierLoggerRing"),
	("TierFileSystem", "Layer4", "TierFileSystemLayer4"),
	("TierFindFiles", "Layer4", "TierFindFilesLayer4"),
	("TierGlob", "Native", "TierGlobNative"),
	("TierFileWatcher", "Layer4", "TierFileWatcherLayer4"),
	("TierSchemeAssets", "Hybrid", "TierSchemeAssetsHybrid"),
	("TierConfiguration", "Eager", "TierConfigurationEager"),
	("TierDiagnostics", "Delta", "TierDiagnosticsDelta"),
	("TierClipboard", "Layer4", "TierClipboardLayer4"),
	("TierOpenExternal", "Layer4", "TierOpenExternalLayer4"),
	("TierExtensionScan", "Parallel", "TierExtensionScanParallel"),
];

/// The comma-joined Cargo features the resolved tier environment selects.
pub fn Features(
	Environment:&bbtree::unsync::BBTreeMap<String, String>,
) -> String {
	let mut Out:Vec<&str> = Vec::new();

	for (Key, Value, Feature) in CargoFeatures {
		if Environment.get(*Key).map(|Each| Each.as_str()) == Some(*Value) {
			Out.push(Feature);
		}
	}

	Out.join(",")
}

/// Emit the tier mirror from the one capability table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a capability default is not one of its
/// values or the mirror cannot be rendered, and `Enum::IO` when it cannot be
/// read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<Emit::Struct> = Vec::new();

	for (Element, Relative) in Mirrors {
		let Text = Render(Element)?;

		let At = LandRoot.join(Relative);

		let Changed = super::Table::Differs(&At, Text.as_bytes(), Producer)?;

		if !DryRun {
			super::Table::Write(&At, &Text, Producer)?;
		}

		Emits.push(Emit::Struct { Changed, Path:At });
	}

	Ok(crate::Codegen::Show::Fn("tier", &Emits))
}

/// Render the tier mirror text; `Element` is accepted for the mirror list but
/// currently unused.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a capability default is not one of its
/// values.
fn Render(Element:&str) -> Type<String> {
	for Each in Capabilities {
		M!(Guard(
			Each.Values.contains(&Each.Default),
			Enum::Manifest(format!(
				"tier {} default `{}` is not one of its values",
				Each.Name, Each.Default
			))
		));
	}

	let _ = Element;

	let Aliases:Vec<String> = Capabilities
		.iter()
		.map(|Each| {
			let Values:Vec<String> = Each
				.Values
				.iter()
				.map(|Value| Hosted::TS::Quote::Fn(Value))
				.collect();

			Hosted::TS::Export::Fn(&Hosted::TS::TypeAlias::Fn(
				&format!("Tier{}Value", Each.Name),
				&Hosted::TS::Union::Fn(&Values),
			))
		})
		.collect();

	let TierMembers:Vec<String> = Capabilities
		.iter()
		.map(|Each| {
			Hosted::TS::Property::Fn(
				Each.Name,
				&Hosted::TS::Invoke_Function::Fn(
					&Hosted::TS::Generic::Fn(
						"Pick",
						&[format!("Tier{}Value", Each.Name)],
					),
					&Hosted::TS::Args::Fn(&[
						Hosted::TS::Quote::Fn(Each.Name),
						Hosted::TS::Quote::Fn(Each.Default),
					]),
				),
			)
		})
		.collect();

	let Aliases_Text = Aliases.join("\n\n");

	let Tier_Text = Hosted::TS::As::Fn(
		&Hosted::TS::Object_Spaced::Fn(&TierMembers),
		"const",
	);

	let Rendered = Hosted::Template::Apply::Fn(
		Template,
		&[("__ALIASES__", &Aliases_Text), ("__TIER__", &Tier_Text)],
	);

	super::Table::Validate("Tier", &Rendered)
}
