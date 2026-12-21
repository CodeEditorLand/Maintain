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

/// The provenance producer stamped on every mirror this generator writes.
const Producer:&str = "Maintain Codegen Tier";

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

	let RecordString = Hosted::TS::Generic(
		"Record",
		&["string".to_string(), "string".to_string()],
	);

	let RecordUnknown = Hosted::TS::Generic(
		"Record",
		&["string".to_string(), "unknown".to_string()],
	);

	let RecordOptional = Hosted::TS::Generic(
		"Record",
		&[
			"string".to_string(),
			Hosted::TS::Union(&[
				"string".to_string(),
				"undefined".to_string(),
			]),
		],
	);

	let EnvShape = Hosted::TS::InlineTypeLiteral(&[Hosted::TS::Property(
		"env?",
		&RecordString,
	)]);

	let EnvMeta = Hosted::TS::Const(
		"EnvMeta",
		None,
		&Hosted::TS::As(
			&Hosted::TS::Paren(&Hosted::TS::Binary(
				&Hosted::TS::Member(
					&Hosted::TS::Paren(&Hosted::TS::As(
						&Hosted::TS::As(
							&Hosted::TS::Member("import", "meta"),
							"unknown",
						),
						&EnvShape,
					)),
					"env",
				),
				"??",
				&Hosted::TS::InlineObject(&[]),
			)),
			&RecordOptional,
		),
	);

	let Injected = Hosted::TS::Const(
		"Injected",
		None,
		&Hosted::TS::Binary(
			&Hosted::TS::Member(
				&Hosted::TS::Paren(&Hosted::TS::As(
					"globalThis",
					&Hosted::TS::InlineTypeLiteral(&[Hosted::TS::Property(
						"__LandTiers?",
						&RecordUnknown,
					)]),
				)),
				"__LandTiers",
			),
			"??",
			&Hosted::TS::InlineObject(&[]),
		),
	);

	let NonEmptyString = |Name:&str| {
		Hosted::TS::Binary(
			&Hosted::TS::Binary(
				&Hosted::TS::Unary("typeof", Name),
				"===",
				&Hosted::TS::Quote("string"),
			),
			"&&",
			&Hosted::TS::Binary(
				&Hosted::TS::Member(Name, "length"),
				">",
				&Hosted::TS::Number(0),
			),
		)
	};

	let PickBody = Hosted::TS::Block(&[
		Hosted::TS::Const(
			"FromInjected",
			None,
			&Hosted::TS::Index("Injected", "Capability"),
		),
		Hosted::TS::Blank(),
		Hosted::TS::If(
			&NonEmptyString("FromInjected"),
			&Hosted::TS::Block(&[Hosted::TS::Return(&Hosted::TS::As(
				"FromInjected",
				"T",
			))]),
			None,
		),
		Hosted::TS::Blank(),
		Hosted::TS::Const(
			"FromEnv",
			None,
			&Hosted::TS::Index(
				"EnvMeta",
				&Hosted::TS::Template(&["Tier", ""], &["Capability".to_string()]),
			),
		),
		Hosted::TS::Blank(),
		Hosted::TS::If(
			&NonEmptyString("FromEnv"),
			&Hosted::TS::Block(&[Hosted::TS::Return(&Hosted::TS::As(
				"FromEnv",
				"T",
			))]),
			None,
		),
		Hosted::TS::Blank(),
		Hosted::TS::Return("Fallback"),
	]);

	let Pick = Hosted::TS::Const(
		"Pick",
		None,
		&Hosted::TS::Arrow(
			Some("T extends string"),
			&[
				Hosted::TS::Param("Capability", "string"),
				Hosted::TS::Param("Fallback", "T"),
			],
			Some("T"),
			&PickBody,
		),
	);

	let TierMembers:Vec<String> = Capabilities
		.iter()
		.map(|Each| {
			Hosted::TS::Property(
				Each.Name,
				&Hosted::TS::Invoke_Function(
					&Hosted::TS::Generic(
						"Pick",
						&[format!("Tier{}Value", Each.Name)],
					),
					&Hosted::TS::Args(&[
						Hosted::TS::Quote(Each.Name),
						Hosted::TS::Quote(Each.Default),
					]),
				),
			)
		})
		.collect();

	let Tier = Hosted::TS::Const(
		"Tier",
		None,
		&Hosted::TS::As(&Hosted::TS::Object_Spaced(&TierMembers), "const"),
	);

	let Log = Hosted::TS::Try(
		&Hosted::TS::Block(&[Hosted::TS::Call(
			"console",
			"info",
			&Hosted::TS::Args(&[
				Hosted::TS::Quote("[LandFix:Tier] Wind tier set resolved:"),
				"Tier".to_string(),
			]),
			false,
		)]),
		&Hosted::TS::Block(&[Hosted::TS::Comment(
			"Production bundles may strip `console`.",
		)]),
	);

	let mut Blocks:Vec<String> = vec![
		Hosted::TS::Comment(
			"Source: Element/Maintain/Configuration/Source/Codegen/Tier.rs",
		),
		Hosted::TS::Comment("Allowed values per capability."),
	];

	for Each in Capabilities {
		let Values:Vec<String> =
			Each.Values.iter().map(|Value| Hosted::TS::Quote(Value)).collect();

		Blocks.push(Hosted::TS::Export(&Hosted::TS::TypeAlias(
			&format!("Tier{}Value", Each.Name),
			&Hosted::TS::Union(&Values),
		)));
	}

	Blocks.push(Hosted::TS::Lines(&[
		Hosted::TS::Comment(
			"Resolution: injected tiers first, then the environment, then the \
			 default.",
		),
		EnvMeta,
	]));

	Blocks.push(Injected);

	Blocks.push(Pick);

	Blocks.push(Tier);

	Blocks.push(Log);

	Blocks.push(Hosted::TS::ExportDefault("Tier"));

	let Rendered = Hosted::TS::Document(&Blocks);

	super::Table::Validate("Tier", &Rendered)
}
