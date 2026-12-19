//! # Codegen::Tier: one tier table, the Wind mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table, write it when its bytes differ and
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

		Values:&["Process", "WebWorker", "Disabled"],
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

		let Changed = super::Table::Differs(&At, Text.as_bytes())?;

		if !DryRun {
			super::Table::Write(&At, &Text)?;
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

	let mut Out = String::new();

	Out.push_str(concat!(
		"// AUTOGENERATED by Maintain Codegen Tier -- DO NOT EDIT.\n",
		"// Source: Element/Maintain/Configuration/Source/Codegen/Tier.rs\n\n",
	));

	Out.push_str("// Allowed values per capability.\n");

	for Each in Capabilities {
		let Union = Each
			.Values
			.iter()
			.map(|Value| format!("\"{Value}\""))
			.collect::<Vec<_>>()
			.join(" | ");

		Out.push_str(&format!(
			"export type Tier{}Value = {Union};\n\n",
			Each.Name
		));
	}

	Out.push_str(
		"// Resolution: injected tiers first, then the environment, then the \
		 default.\n",
	);

	Out.push_str(
		"const EnvMeta = ((import.meta as unknown as { env?: Record<string, \
		 string> })\n	.env ?? {}) as Record<string, string | undefined>;\n\n",
	);

	Out.push_str(
		"const Injected =\n\t(globalThis as { __LandTiers?: Record<string, \
		 unknown> }).__LandTiers ?? {};\n\n",
	);

	Out.push_str(
		"const Pick = <T extends string>(Capability: string, Fallback: T): T \
		 => {\n",
	);

	Out.push_str("\tconst FromInjected = Injected[Capability];\n\n");

	Out.push_str(
		"\tif (typeof FromInjected === \"string\" && FromInjected.length > 0) \
		 {\n\t\treturn FromInjected as T;\n\t}\n\n",
	);

	Out.push_str("	const FromEnv = EnvMeta[`Tier${Capability}`];\n\n");

	Out.push_str(
		"	if (typeof FromEnv === \"string\" && FromEnv.length > 0) {\n		\
		 return FromEnv as T;\n	}\n\n",
	);

	Out.push_str("\treturn Fallback;\n};\n\n");

	Out.push_str("const Tier = {\n");

	for Each in Capabilities {
		Out.push_str(&format!(
			"\t{}: Pick<Tier{}Value>(\"{}\", \"{}\"),\n\n",
			Each.Name, Each.Name, Each.Name, Each.Default
		));
	}

	Out.push_str("} as const;\n\n");

	Out.push_str(
		"try {\n	console.info(\"[LandFix:Tier] Wind tier set resolved:\", \
		 Tier);\n} catch {\n	// Production bundles may strip `console`.\n}\n\n",
	);

	Out.push_str("export default Tier;\n");

	Ok(Out)
}
