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
		Name:"RemoteProcedureCall",

		Values:&["gRPC", "SharedMemory"],

		Default:"gRPC",
	},
	Capability {
		Name:"HTTPProxy",

		Values:&["HandRolled", "Hyper"],

		Default:"HandRolled",
	},
	Capability {
		Name:"Logger",

		Values:&["Standard", "Ring"],

		Default:"Standard",
	},
	Capability {
		Name:"FileSystem",

		Values:&["Layer2", "Layer3", "Layer4"],

		Default:"Layer2",
	},
	Capability {
		Name:"FindFiles",

		Values:&["Layer3", "Layer4"],

		Default:"Layer3",
	},
	Capability {
		Name:"Glob",

		Values:&["JavaScript", "Native"],

		Default:"JavaScript",
	},
	Capability {
		Name:"FileWatcher",

		Values:&["Stub", "Layer4"],

		Default:"Layer4",
	},
	Capability {
		Name:"SchemeAssets",

		Values:&["Embedded", "FileSystem", "Hybrid"],

		Default:"Embedded",
	},
	Capability {
		Name:"Configuration",

		Values:&["Cache", "Eager"],

		Default:"Cache",
	},
	Capability {
		Name:"Diagnostics",

		Values:&["Full", "Delta"],

		Default:"Full",
	},
	Capability {
		Name:"Clipboard",

		Values:&["Layer3", "Layer4", "Layer5"],

		Default:"Layer3",
	},
	Capability {
		Name:"OpenExternal",

		Values:&["Layer3", "Layer4"],

		Default:"Layer3",
	},
	Capability {
		Name:"DocumentMirror",

		Values:&["Full", "Lazy"],

		Default:"Full",
	},
	Capability {
		Name:"ExtensionActivation",

		Values:&["Sequential", "Parallel4", "Parallel8", "Parallel16"],

		Default:"Parallel8",
	},
	Capability {
		Name:"ExtensionScan",

		Values:&["Sequential", "Parallel"],

		Default:"Sequential",
	},
	Capability {
		Name:"ModuleCache",

		Values:&["Off", "Simple", "Shared"],

		Default:"Simple",
	},
	Capability {
		Name:"Telemetry",

		Values:&["Synchronous", "Batched", "Off"],

		Default:"Synchronous",
	},
	Capability {
		Name:"IPC",

		Values:&["Mountain", "NodeDeferred", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"Terminal",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability { Name:"SCM", Values:&["Mountain", "Node"], Default:"Mountain" },
	Capability {
		Name:"Debug",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"LanguageFeatures",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"Search",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"OutputChannel",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"NativeHost",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"TreeView",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"Storage",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"Model",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"Tasks",

		Values:&["Mountain", "Node", "WebSocket"],

		Default:"Node",
	},
	Capability {
		Name:"Auth",

		Values:&["Mountain", "Node", "WebSocket"],

		Default:"Node",
	},
	Capability {
		Name:"Encryption",

		Values:&["Mountain", "Node"],

		Default:"Mountain",
	},
	Capability {
		Name:"ExtensionHost",

		Values:&["Process", "WebWorker", "Disabled"],

		Default:"Process",
	},
	Capability {
		Name:"WebSocket",

		Values:&["Disabled", "Mountain", "Mist"],

		Default:"Disabled",
	},
];

/// The two Elements that carry the generated mirror and how each resolves the
/// environment.
const Mirrors:&[(&str, &str)] = &[
	("Cocoon", "Element/Cocoon/Source/Utility/Tier.ts"),
	("Wind", "Element/Wind/Source/Utility/Tier.ts"),
];

/// Emit both tier mirrors from the one capability table.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<Emit::Struct> = Vec::new();

	for (Element, Relative) in Mirrors {
		let Text = Render(Element)?;

		let At = LandRoot.join(Relative);

		let Changed = super::Table::Differs(&At, Text.as_bytes())?;

		if !DryRun {
			super::Table::Write(&At, &Text)?;
		}

		Emits.push(Emit::Struct { Path:At, Changed });
	}

	Ok(crate::Codegen::Show::Fn("tier", &Emits))
}

/// Render one Element's tier mirror.
fn Render(Element:&str) -> Type<String> {
	for Each in Capabilities {
		if !Each.Values.contains(&Each.Default) {
			return Err(Enum::Manifest(format!(
				"tier {} default `{}` is not one of its values",
				Each.Name, Each.Default
			)));
		}
	}

	let Cocoon = Element == "Cocoon";

	let mut Out = String::new();

	Out.push_str(concat!(
		"// AUTOGENERATED by Maintain Codegen Tier -- DO NOT EDIT.\n",
		"// Source: Element/Maintain/Configuration/Source/Codegen/Tier.rs\n\n",
	));

	if Cocoon {
		Out.push_str("import LandFixLog from \"./Land/Fix/Log.js\";\n\n");
	}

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

	if !Cocoon {
		Out.push_str(
			"const EnvMeta = ((import.meta as unknown as { env?: \
			 Record<string, string> })\n\t.env ?? {}) as Record<string, \
			 string | undefined>;\n\n",
		);
	}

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

	if Cocoon {
		Out.push_str(
			"\tconst FromEnvironment = process.env[`Tier${Capability}`];\n\n",
		);
	} else {
		Out.push_str("\tconst FromEnv = EnvMeta[`Tier${Capability}`];\n\n");
	}

	if Cocoon {
		Out.push_str(
			"\tif (typeof FromEnvironment === \"string\" && \
			 FromEnvironment.length > 0) {\n\t\treturn FromEnvironment as \
			 T;\n\t}\n\n",
		);
	} else {
		Out.push_str(
			"\tif (typeof FromEnv === \"string\" && FromEnv.length > 0) \
			 {\n\t\treturn FromEnv as T;\n\t}\n\n",
		);
	}

	Out.push_str("\treturn Fallback;\n};\n\n");

	Out.push_str("const Tier = {\n");

	for Each in Capabilities {
		Out.push_str(&format!(
			"\t{}: Pick<Tier{}Value>(\"{}\", \"{}\"),\n\n",
			Each.Name, Each.Name, Each.Name, Each.Default
		));
	}

	Out.push_str("} as const;\n\n");

	if Cocoon {
		Out.push_str(
			"LandFixLog.Info(\"Tier\", `Cocoon tier set resolved: \
			 ${JSON.stringify(Tier)}`);\n\n",
		);
	} else {
		Out.push_str(
			"try {\n\tconsole.info(\"[LandFix:Tier] Wind tier set \
			 resolved:\", Tier);\n} catch {\n\t// Production bundles may \
			 strip `console`.\n}\n\n",
		);
	}

	Out.push_str("export default Tier;\n");

	Ok(Out)
}
