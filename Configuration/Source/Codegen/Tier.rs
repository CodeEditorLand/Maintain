//! # Codegen::Tier: one tier table, the Wind mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table through the TypeScript machine over the
//!   authored `Tier.ts` skeleton, write it when its bytes differ and `DryRun`
//!   is false, and return whether it changed.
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

use Syntactic::TypeScript::Model::{Kind, Module, Patch, Section, Value};

use crate::Runtime::Error::{Enum, Result::Type};
use super::Emit;

/// The provenance producer stamped on every mirror this generator writes.
const Producer:&str = "Maintain Codegen Tier";

/// The authored `Tier.ts` skeleton the TypeScript machine splits into its head,
/// resolution code and tail.
const Skeleton:&str = include_str!("Tier.ts");

/// The marker that starts the authored resolution code.
const Resolution_Marker:&str = "// Resolution:";

/// The sentinel declaration the generated `Tier` const replaces.
const Tier_Sentinel:&str = "const Tier = {} as const;";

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
///
/// Empty: the tier values are runtime `Tier*` environment constants; none
/// currently maps to a Cargo feature that gates code.
pub const CargoFeatures:&[(&str, &str, &str)] = &[];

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

	let (Head, Rest) =
		Skeleton.split_once(Resolution_Marker).ok_or_else(|| {
			Enum::Manifest("tier skeleton has no resolution marker".to_string())
		})?;

	let (Middle, Tail) = Rest.split_once(Tier_Sentinel).ok_or_else(|| {
		Enum::Manifest("tier skeleton has no Tier declaration".to_string())
	})?;

	let mut Sections:Vec<Section> = Vec::new();

	Sections.push(Section::Text(Head.to_string()));

	for Each in Capabilities {
		let Values:Vec<Value> = Each
			.Values
			.iter()
			.map(|Value| Value::String(Value.to_string()))
			.collect();

		Sections.push(Section::Declaration(Patch {
			Name:format!("Tier{}Value", Each.Name),
			Value:Value::Union(Values),
			Kind:Kind::TypeAlias,
			Export:true,
			Doc:None,
			Type:None,
			Members:Vec::new(),
		}));
	}

	let mut Between = String::new();

	Between.push(';');

	Between.push_str("\n\n");

	Between.push_str(Resolution_Marker);

	Between.push_str(Middle);

	Sections.push(Section::Text(Between));

	let Members:Vec<(String, Value)> = Capabilities
		.iter()
		.map(|Each| {
			let Args = vec![
				Value::String(Each.Name.to_string()),
				Value::String(Each.Default.to_string()),
			];

			(
				Each.Name.to_string(),
				Value::Call {
					Name:"Pick".to_string(),
					Generic:vec![format!("Tier{}Value", Each.Name)],
					Args,
				},
			)
		})
		.collect();

	Sections.push(Section::Declaration(Patch {
		Name:"Tier".to_string(),
		Value:Value::AsConst(Box::new(Value::Object_Spaced(Members))),
		Kind:Kind::Const,
		Export:false,
		Doc:None,
		Type:None,
		Members:Vec::new(),
	}));

	Sections.push(Section::Text(Tail.to_string()));

	let Rendered = Syntactic::TypeScript::Machine::Module(&Module { Sections })
		.map_err(Enum::Manifest)?;

	super::Table::Validate("Tier", &Rendered)
}
