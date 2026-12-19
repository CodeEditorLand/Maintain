//! # Codegen::Tier: one tier table, both Element mirrors
//!
//! ## What this is
//!
//! The tier-gating capability table (`Tier<Capability>` values, allowed values
//! and default) declared once, rendered into `Element/Cocoon/Source/Utility/
//! Tier.ts` and `Element/Wind/Source/Utility/Tier.ts` - the two resolvers that
//! read the same `.env.Land*` keys through their own runtime channel
//! (`process.env` in Cocoon, `import.meta.env` in Wind).
//!
//! ## Why it exists
//!
//! The two mirrors were hand-kept and had already drifted (`FileWatcher`
//! defaulted to `Layer4` in Cocoon and `Stub` in Wind). One table means a new
//! tier or a changed default is one row, and the mirrors cannot disagree.
//!
//! ## What it refuses
//!
//! - A capability without values or a default outside its values: refused
//!   before rendering.
//! - A write in a dry run: `--DryRun` compares and reports, never writes.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
use super::Emit;

/// One tier-gated capability: the property name, its allowed values and the
/// default (which must be one of the values).
struct Capability {
	Name:&'static str,

	Values:&'static [&'static str],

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

/// The Element that carries the generated mirror and how it resolves the
/// environment. Cocoon's mirror is retired with its extension-host
/// reimplementation; only Wind still reads the tier table.
const Mirrors:&[(&str, &str)] =
	&[("Wind", "Element/Wind/Source/Utility/Tier.ts")];

/// Emit the tier mirror from the one capability table.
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

/// Render one Element's tier mirror.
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
