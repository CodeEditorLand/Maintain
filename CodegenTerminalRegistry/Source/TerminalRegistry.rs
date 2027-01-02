//! # CodegenTerminalRegistry::TerminalRegistry: project the terminal registry to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Terminal::Table` through `Common::Terminal::Validate::Table`,
//!   render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/TerminalRegistry.rs`,
//!   render the TypeScript projection
//!   `Element/Common/TypeScript/Generated/TerminalRegistry.ts`, render the
//!   compact OSC and shell-type constants module
//!   `Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts`
//!   re-exported by that projection, write each only when its bytes differ and
//!   `DryRun` is false, and return whether any file changed.
//! - `MUST` derive every output from `Common::Terminal::Table` rows (mechanism:
//!   the render helpers read the table constants only).
//! - `MUST` emit the TypeScript row tables as one shared string pool plus
//!   positional row tuples decoded at load by thin per-table helpers; the
//!   exported names, types, row order and values stay unchanged.
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   terminal-table material, renderer identity and producer before rendering;
//!   a hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, missed outputs render concurrently on the bounded ordered
//!   pool, then write through the one write stage in declaration order and
//!   record their pre-render markers on a real run.
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Projects static rows and lookup helpers; runtime profile resolution and
//!   environment merging stay in `Common::Terminal::{Resolve,Environment}`.

/// Emit the Rust and TypeScript terminal registry projections.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	Common::Terminal::Validate::Table().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("terminal registry: {Cause}"))
	})?;

	let Producer = "Maintain Codegen TerminalRegistry";

	let mut Parts: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::Shell::Rows::Const {
		Parts.push(format!("shell\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::Profile::Rows::Const {
		Parts.push(format!("profile\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::DefaultStep::Rows::Const {
		Parts.push(format!("default-step\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::Environment::Rows::Const {
		Parts.push(format!("environment\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::OSC::Rows::Const {
		Parts.push(format!("osc\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::PTY::Rows::Const {
		Parts.push(format!("pty\t{Each:?}"));
	}

	for Each in Common::Terminal::Table::Persistence::Rows::Const {
		Parts.push(format!("persistence\t{Each:?}"));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Material = Emit::Skip::Digest_Material(&Refs);

	::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs",
				),
				Producer,
				Renderer: "Codegen::Generator::TerminalRegistry::RenderRust/1",
				Material: Material.clone(),
				Render: Box::new(|| Ok(Render_Rust().into_bytes())),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/TypeScript/Generated/TerminalRegistry.ts",
				),
				Producer,
				Renderer: "Codegen::Generator::TerminalRegistry::RenderTypeScript/1",
				Material: Material.clone(),
				Render: Box::new(|| Ok(Render_TypeScript().into_bytes())),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts",
				),
				Producer,
				Renderer: "Codegen::Generator::TerminalRegistry::RenderTypeScriptConstants/1",
				Material,
				Render: Box::new(|| {
					Ok(Render_TypeScript_Constants().into_bytes())
				}),
			},
		],
	)
}

fn Render_Rust() -> String {
	let mut Out = String::from(
		"//! # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence constants\n//!\n//! Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`;\n//! consume through `Common::Generated::TerminalRegistry`. Do not edit by hand.\n\n",
	);

	for Each in Common::Terminal::Table::Shell::Rows::Const {
		let _ = write!(
			Out,
			"/// `{}` ({}) shell family.\npub const Shell_{}:&str = {:?};\n\n",
			Each.ID, Each.UpstreamName, Each.Symbol, Each.ID
		);
	}

	for Each in Common::Terminal::Table::Profile::Rows::Const {
		let _ = write!(
			Out,
			"/// `{}` profile.\npub const Profile_{}:&str = {:?};\n\n",
			Each.Name, Each.Symbol, Each.Name
		);
	}

	for Each in Common::Terminal::Table::OSC::Rows::Const {
		let _ = write!(
			Out,
			"/// `{}` ({:?} {}).\npub const OSC_{}:&str = {:?};\n\n",
			Each.Format, Each.Protocol, Each.Ps, Each.Symbol, Each.Code
		);

		if Each.LandCode != Each.Code {
			let _ = write!(
				Out,
				"/// Land parser code for `{}`.\npub const OSCLand_{}:&str = {:?};\n\n",
				Each.Symbol, Each.Symbol, Each.LandCode
			);
		}
	}

	for Each in Common::Terminal::Table::Environment::Rows::Const {
		let _ = write!(
			Out,
			"/// `{}` environment key ({:?}).\npub const Environment_{}:&str = {:?};\n\n",
			Each.Key, Each.Kind, Each.Symbol, Each.Key
		);

		if Each.Kind == Common::Terminal::Environment::Kind::Set {
			let _ = write!(
				Out,
				"/// Fixed value for `{}`.\npub const EnvironmentValue_{}:&str = {:?};\n\n",
				Each.Symbol, Each.Symbol, Each.Value
			);
		}
	}

	for Each in Common::Terminal::Table::PTY::Rows::Const {
		let _ = write!(
			Out,
			"/// `{}` PTY backend ({:?}).\npub const PTY_{}:&str = {:?};\n\n",
			Each.ID, Each.Status, Each.Symbol, Each.ID
		);
	}

	for Each in Common::Terminal::Table::Persistence::Rows::Const {
		if !Each.Key.is_empty() {
			let _ = write!(
				Out,
				"/// `{}` persistence key ({:?}).\npub const Setting_{}:&str = {:?};\n\n",
				Each.Key, Each.Kind, Each.Symbol, Each.Key
			);
		}
	}

	let _ = write!(
		Out,
		"/// Number of shell rows.\npub const ShellCount:usize = {};\n\n/// Number of profile rows.\npub const ProfileCount:usize = {};\n\n/// Number of default-step rows.\npub const DefaultStepCount:usize = {};\n\n/// Number of environment rows.\npub const EnvironmentCount:usize = {};\n\n/// Number of OSC rows.\npub const OSCCount:usize = {};\n\n/// Number of PTY backend rows.\npub const PTYCount:usize = {};\n\n/// Number of persistence rows.\npub const PersistenceCount:usize = {};\n",
		Common::Terminal::Table::Shell::Rows::Const.len(),
		Common::Terminal::Table::Profile::Rows::Const.len(),
		Common::Terminal::Table::DefaultStep::Rows::Const.len(),
		Common::Terminal::Table::Environment::Rows::Const.len(),
		Common::Terminal::Table::OSC::Rows::Const.len(),
		Common::Terminal::Table::PTY::Rows::Const.len(),
		Common::Terminal::Table::Persistence::Rows::Const.len(),
	);

	Out
}

fn Quote(Value: &str) -> String { format!("{:?}", Value) }

/// Intern one registry string in the shared generated pool, returning its
/// index.
fn Intern(
	Pool: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, usize>,

	Text: &str,
) -> usize {
	if let Some(At) = Seen.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Seen.insert(Text.to_string(), At);

	At
}

/// Map one string list to its comma-separated pool indices.
fn Indices(
	Pool: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, usize>,

	Values: &[&str],
) -> String {
	Values
		.iter()
		.map(|Each| Intern(Pool, Seen, Each).to_string())
		.collect::<Vec<String>>()
		.join(", ")
}

/// Map one nullable string to its pool index or `null`.
fn Nullable(
	Pool: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, usize>,

	Value: Option<&str>,
) -> String {
	match Value {
		Some(Text) => Intern(Pool, Seen, Text).to_string(),

		None => String::from("null"),
	}
}

/// Emit one packed table: positional row tuples decoded by its thin helper.
fn Push_Table(
	Out: &mut String,

	Name: &str,

	Type_Name: &str,

	Tuple_Type: &str,

	Rows: &[String],

	Decoder: &str,
) {
	let _ = write!(
		Out,
		"const {Name}Values: readonly (readonly [{Tuple_Type}])[] = [\n{}\n];\n\n{Decoder}\n\nexport const {Name}: readonly {Type_Name}[] = {Name}Values.map(Decode{Type_Name});\n\n",
		Rows.join("\n"),
	);
}

/// Emit one sorted row-order index array for binary-search lookups.
fn Push_Order(Out: &mut String, Name: &str, Order: &[usize]) {
	let Values: Vec<String> =
		Order.iter().map(|Each| Each.to_string()).collect();

	let _ = write!(
		Out,
		"const {Name}: readonly number[] = [{}];\n\n",
		Values.join(", ")
	);
}
fn Render_TypeScript() -> String {
	let mut Pool: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Shells: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::Shell::Rows::Const {
		Shells.push(format!(
			"\t[{}, {}, {}, {}, {}, [{}], {}, {}, [{}], [{}], [{}], {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, Each.ID),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, Each.UpstreamName),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Family)),
			match Each.VanillaValue {
				Some(Value) => Value.to_string(),

				None => String::from("null"),
			},
			Indices(&mut Pool, &mut Seen, Each.VanillaKeys),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.LandType)),
			Intern(&mut Pool, &mut Seen, Each.ProfileName),
			Indices(&mut Pool, &mut Seen, Each.Aliases),
			Indices(&mut Pool, &mut Seen, Each.Executables),
			Indices(&mut Pool, &mut Seen, Each.WindowsExecutables),
			Nullable(&mut Pool, &mut Seen, Each.EnvironmentFirst),
			u8::from(Each.GitBashProbe),
			match &Each.Integration {
				Some(Value) =>
					format!(
						"[{}, {}]",
						Intern(&mut Pool, &mut Seen, Value.Script),
						Intern(
							&mut Pool,
							&mut Seen,
							&format!("{:?}", Value.Kind)
						),
					),

				None => String::from("null"),
			},
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut Profiles: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::Profile::Rows::Const {
		let Environment: Vec<String> = Each
			.Environment
			.iter()
			.map(|(Key, Value)| {
				format!(
					"[{}, {}]",
					Intern(&mut Pool, &mut Seen, *Key),
					Intern(&mut Pool, &mut Seen, *Value),
				)
			})
			.collect();

		Profiles.push(format!(
			"\t[{}, {}, {}, {}, {}, [{}], [{}], [{}], {}, {}],",
			Intern(&mut Pool, &mut Seen, Each.Name),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Platform)),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Source)),
			Intern(&mut Pool, &mut Seen, Each.Shell),
			Indices(&mut Pool, &mut Seen, Each.Executables),
			Indices(&mut Pool, &mut Seen, Each.Args),
			Environment.join(", "),
			u8::from(Each.AutoDetected),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut DefaultSteps: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::DefaultStep::Rows::Const {
		DefaultSteps.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Platform)),
			Each.Order,
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Kind)),
			Intern(&mut Pool, &mut Seen, Each.Value),
			Intern(&mut Pool, &mut Seen, Each.Profile),
			Intern(&mut Pool, &mut Seen, Each.Name),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut Environments: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::Environment::Rows::Const {
		Environments.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, Each.Key),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, Each.Value),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Kind)),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Layer)),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Platform)),
			u8::from(Each.Implemented),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut OSCs: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::OSC::Rows::Const {
		OSCs.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Protocol)),
			Each.Ps,
			Intern(&mut Pool, &mut Seen, Each.Code),
			Intern(&mut Pool, &mut Seen, Each.LandCode),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Action)),
			Intern(&mut Pool, &mut Seen, Each.Format),
			Intern(&mut Pool, &mut Seen, Each.LandFormat),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Nonce)),
			u8::from(Each.Handled),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut PTYBackends: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::PTY::Rows::Const {
		PTYBackends.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, Each.ID),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Status)),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Platforms)),
			Intern(&mut Pool, &mut Seen, Each.Owner),
			Intern(&mut Pool, &mut Seen, Each.Spawn),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let mut Persistence: Vec<String> = Vec::new();

	for Each in Common::Terminal::Table::Persistence::Rows::Const {
		Persistence.push(format!(
			"\t[{}, {}, {}, {}, {}, {}, [{}], {}, {}, {}, {}],",
			Intern(&mut Pool, &mut Seen, Each.ID),
			Intern(&mut Pool, &mut Seen, Each.Symbol),
			Intern(&mut Pool, &mut Seen, Each.Key),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.Kind)),
			Intern(&mut Pool, &mut Seen, &format!("{:?}", Each.ValueType)),
			Intern(&mut Pool, &mut Seen, Each.Default),
			Indices(&mut Pool, &mut Seen, Each.EnumValues),
			Intern(&mut Pool, &mut Seen, Each.Scope),
			u8::from(Each.Implemented),
			Intern(&mut Pool, &mut Seen, Each.Owner),
			Intern(&mut Pool, &mut Seen, Each.Upstream),
		));
	}

	let Strings: Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let Strings_Text = Strings.join("\n");

	let mut Out = String::from(
		r#"/**
 * # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence registry
 *
 * Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`.
 * Do not edit by hand. The terminal OSC and shell-type constants live in
 * `TerminalRegistry/Constants.ts` and are re-exported here for existing consumers.
 */

export type TerminalPlatform = "Any" | "Windows" | "Unix";

export type TerminalShellFamily = "Posix" | "Windows" | "General";

export type TerminalShellLandType =
	| "Unknown"
	| "Bash"
	| "Fish"
	| "PowerShell"
	| "Zsh";

export type TerminalInjectionKind =
	| "ArgumentsAfter"
	| "InitCommand"
	| "ZdotDirectory"
	| "PowerShell";

export interface TerminalIntegration {
	readonly Script: string;

	readonly Kind: TerminalInjectionKind;
}

export interface TerminalShellRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly UpstreamName: string;

	readonly Family: TerminalShellFamily;

	readonly VanillaValue: number | null;

	readonly VanillaKeys: readonly string[];

	readonly LandType: TerminalShellLandType;

	readonly ProfileName: string;

	readonly Aliases: readonly string[];

	readonly Executables: readonly string[];

	readonly WindowsExecutables: readonly string[];

	readonly EnvironmentFirst: string | null;

	readonly GitBashProbe: boolean;

	readonly Integration: TerminalIntegration | null;

	readonly Upstream: string;
}

"#,
	);

	let _ = write!(
		Out,
		"const TerminalRegistryStrings: readonly string[] = [\n{}\n];\n\n",
		Strings_Text,
	);

	Push_Table(
		&mut Out,
		"TerminalShells",
		"TerminalShellRow",
		"number, number, number, number, number | null, readonly number[], number, number, readonly number[], readonly number[], readonly number[], number | null, 0 | 1, readonly [number, number] | null, number",
		&Shells,
		r#"const DecodeTerminalShellRow = (Values: readonly [number, number, number, number, number | null, readonly number[], number, number, readonly number[], readonly number[], readonly number[], number | null, 0 | 1, readonly [number, number] | null, number]): TerminalShellRow => {
	const [ID, Symbol, UpstreamName, Family, VanillaValue, VanillaKeys, LandType, ProfileName, Aliases, Executables, WindowsExecutables, EnvironmentFirst, GitBashProbe, Integration, Upstream] = Values;

	return {
		ID: TerminalRegistryStrings[ID]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		UpstreamName: TerminalRegistryStrings[UpstreamName]!,
		Family: TerminalRegistryStrings[Family]! as TerminalShellFamily,
		VanillaValue,
		VanillaKeys: VanillaKeys.map((Each) => TerminalRegistryStrings[Each]!),
		LandType: TerminalRegistryStrings[LandType]! as TerminalShellLandType,
		ProfileName: TerminalRegistryStrings[ProfileName]!,
		Aliases: Aliases.map((Each) => TerminalRegistryStrings[Each]!),
		Executables: Executables.map((Each) => TerminalRegistryStrings[Each]!),
		WindowsExecutables: WindowsExecutables.map((Each) => TerminalRegistryStrings[Each]!),
		EnvironmentFirst: EnvironmentFirst === null ? null : TerminalRegistryStrings[EnvironmentFirst]!,
		GitBashProbe: GitBashProbe === 1,
		Integration: Integration === null ? null : { Script: TerminalRegistryStrings[Integration[0]]!, Kind: TerminalRegistryStrings[Integration[1]]! as TerminalInjectionKind },
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(
		r#"export type TerminalProfileSource =
	| "PowerShell"
	| "GitBash"
	| "Path"
	| "UnixShells"
	| "Wsl";

export interface TerminalProfileRow {
	readonly Name: string;

	readonly Symbol: string;

	readonly Platform: TerminalPlatform;

	readonly Source: TerminalProfileSource;

	readonly Shell: string;

	readonly Executables: readonly string[];

	readonly Args: readonly string[];

	readonly Environment: readonly (readonly [string, string])[];

	readonly AutoDetected: boolean;

	readonly Upstream: string;
}

"#,
	);

	Push_Table(
		&mut Out,
		"TerminalProfiles",
		"TerminalProfileRow",
		"number, number, number, number, number, readonly number[], readonly number[], readonly (readonly [number, number])[], 0 | 1, number",
		&Profiles,
		r#"const DecodeTerminalProfileRow = (Values: readonly [number, number, number, number, number, readonly number[], readonly number[], readonly (readonly [number, number])[], 0 | 1, number]): TerminalProfileRow => {
	const [Name, Symbol, Platform, Source, Shell, Executables, Args, Environment, AutoDetected, Upstream] = Values;

	return {
		Name: TerminalRegistryStrings[Name]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		Platform: TerminalRegistryStrings[Platform]! as TerminalPlatform,
		Source: TerminalRegistryStrings[Source]! as TerminalProfileSource,
		Shell: TerminalRegistryStrings[Shell]!,
		Executables: Executables.map((Each) => TerminalRegistryStrings[Each]!),
		Args: Args.map((Each) => TerminalRegistryStrings[Each]!),
		Environment: Environment.map(([Key, Value]) => [TerminalRegistryStrings[Key]!, TerminalRegistryStrings[Value]!] as const),
		AutoDetected: AutoDetected === 1,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(
		r#"export type TerminalDefaultStepKind =
	| "Environment"
	| "Path"
	| "Absolute"
	| "Fallback";

export interface TerminalDefaultStepRow {
	readonly Platform: TerminalPlatform;

	readonly Order: number;

	readonly Kind: TerminalDefaultStepKind;

	readonly Value: string;

	readonly Profile: string;

	readonly Name: string;

	readonly Upstream: string;
}

"#,
	);

	Push_Table(
		&mut Out,
		"TerminalDefaultSteps",
		"TerminalDefaultStepRow",
		"number, number, number, number, number, number, number",
		&DefaultSteps,
		r#"const DecodeTerminalDefaultStepRow = (Values: readonly [number, number, number, number, number, number, number]): TerminalDefaultStepRow => {
	const [Platform, Order, Kind, Value, Profile, Name, Upstream] = Values;

	return {
		Platform: TerminalRegistryStrings[Platform]! as TerminalPlatform,
		Order,
		Kind: TerminalRegistryStrings[Kind]! as TerminalDefaultStepKind,
		Value: TerminalRegistryStrings[Value]!,
		Profile: TerminalRegistryStrings[Profile]!,
		Name: TerminalRegistryStrings[Name]!,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(r#"export type TerminalEnvironmentKind = "StripPrefix" | "Set" | "Dynamic" | "Gate";

export type TerminalEnvironmentLayer =
	| "Inherited"
	| "Identity"
	| "Collection"
	| "Normalize"
	| "TerminalType"
	| "ShellIntegration"
	| "Nonce"
	| "Launch";

export interface TerminalEnvironmentRow {
	readonly Key: string;

	readonly Symbol: string;

	readonly Value: string;

	readonly Kind: TerminalEnvironmentKind;

	readonly Layer: TerminalEnvironmentLayer;

	readonly Platform: TerminalPlatform;

	readonly Implemented: boolean;

	readonly Upstream: string;
}

"#);

	Push_Table(
		&mut Out,
		"TerminalEnvironmentRows",
		"TerminalEnvironmentRow",
		"number, number, number, number, number, number, 0 | 1, number",
		&Environments,
		r#"const DecodeTerminalEnvironmentRow = (Values: readonly [number, number, number, number, number, number, 0 | 1, number]): TerminalEnvironmentRow => {
	const [Key, Symbol, Value, Kind, Layer, Platform, Implemented, Upstream] = Values;

	return {
		Key: TerminalRegistryStrings[Key]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		Value: TerminalRegistryStrings[Value]!,
		Kind: TerminalRegistryStrings[Kind]! as TerminalEnvironmentKind,
		Layer: TerminalRegistryStrings[Layer]! as TerminalEnvironmentLayer,
		Platform: TerminalRegistryStrings[Platform]! as TerminalPlatform,
		Implemented: Implemented === 1,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(
		r#"export type TerminalOSCProtocol =
	| "FinalTerm"
	| "VSCode"
	| "ITerm"
	| "SetCWD"
	| "SetWindowsFriendlyCWD";

export type TerminalOSCAction =
	| "PromptStart"
	| "CommandStart"
	| "CommandExecuted"
	| "CommandFinished"
	| "CommandLine"
	| "ContinuationStart"
	| "ContinuationEnd"
	| "RightPromptStart"
	| "RightPromptEnd"
	| "Property"
	| "SetMark"
	| "EnvironmentJSON"
	| "EnvironmentDelete"
	| "EnvironmentStart"
	| "EnvironmentEntry"
	| "EnvironmentEnd"
	| "CurrentDirectory"
	| "SetWindowsFriendlyCWD";

export type TerminalOSCNonce = "None" | "Optional" | "Required";

export interface TerminalOSCRow {
	readonly Protocol: TerminalOSCProtocol;

	readonly Ps: number;

	readonly Code: string;

	readonly LandCode: string;

	readonly Symbol: string;

	readonly Action: TerminalOSCAction;

	readonly Format: string;

	readonly LandFormat: string;

	readonly Nonce: TerminalOSCNonce;

	readonly Handled: boolean;

	readonly Upstream: string;
}

"#,
	);

	Push_Table(
		&mut Out,
		"TerminalOSCRows",
		"TerminalOSCRow",
		"number, number, number, number, number, number, number, number, number, 0 | 1, number",
		&OSCs,
		r#"const DecodeTerminalOSCRow = (Values: readonly [number, number, number, number, number, number, number, number, number, 0 | 1, number]): TerminalOSCRow => {
	const [Protocol, Ps, Code, LandCode, Symbol, Action, Format, LandFormat, Nonce, Handled, Upstream] = Values;

	return {
		Protocol: TerminalRegistryStrings[Protocol]! as TerminalOSCProtocol,
		Ps,
		Code: TerminalRegistryStrings[Code]!,
		LandCode: TerminalRegistryStrings[LandCode]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		Action: TerminalRegistryStrings[Action]! as TerminalOSCAction,
		Format: TerminalRegistryStrings[Format]!,
		LandFormat: TerminalRegistryStrings[LandFormat]!,
		Nonce: TerminalRegistryStrings[Nonce]! as TerminalOSCNonce,
		Handled: Handled === 1,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(
		r#"export type TerminalPTYStatus = "Implemented" | "UpstreamOnly" | "Removed";

export interface TerminalPTYBackendRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly Status: TerminalPTYStatus;

	readonly Platforms: TerminalPlatform;

	readonly Owner: string;

	readonly Spawn: string;

	readonly Upstream: string;
}

"#,
	);

	Push_Table(
		&mut Out,
		"TerminalPTYBackends",
		"TerminalPTYBackendRow",
		"number, number, number, number, number, number, number",
		&PTYBackends,
		r#"const DecodeTerminalPTYBackendRow = (Values: readonly [number, number, number, number, number, number, number]): TerminalPTYBackendRow => {
	const [ID, Symbol, Status, Platforms, Owner, Spawn, Upstream] = Values;

	return {
		ID: TerminalRegistryStrings[ID]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		Status: TerminalRegistryStrings[Status]! as TerminalPTYStatus,
		Platforms: TerminalRegistryStrings[Platforms]! as TerminalPlatform,
		Owner: TerminalRegistryStrings[Owner]!,
		Spawn: TerminalRegistryStrings[Spawn]!,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	Out.push_str(
		r#"export type TerminalPersistenceKind =
	| "Setting"
	| "PlatformSetting"
	| "LegacySetting"
	| "StorageKey";

export type TerminalPersistenceValueType =
	| "Boolean"
	| "String"
	| "Integer"
	| "Number"
	| "Object"
	| "Array"
	| "Dynamic";

export interface TerminalPersistenceRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly Key: string;

	readonly Kind: TerminalPersistenceKind;

	readonly ValueType: TerminalPersistenceValueType;

	readonly Default: string;

	readonly EnumValues: readonly string[];

	readonly Scope: string;

	readonly Implemented: boolean;

	readonly Owner: string;

	readonly Upstream: string;
}

"#,
	);

	Push_Table(
		&mut Out,
		"TerminalPersistenceRows",
		"TerminalPersistenceRow",
		"number, number, number, number, number, number, readonly number[], number, 0 | 1, number, number",
		&Persistence,
		r#"const DecodeTerminalPersistenceRow = (Values: readonly [number, number, number, number, number, number, readonly number[], number, 0 | 1, number, number]): TerminalPersistenceRow => {
	const [ID, Symbol, Key, Kind, ValueType, Default, EnumValues, Scope, Implemented, Owner, Upstream] = Values;

	return {
		ID: TerminalRegistryStrings[ID]!,
		Symbol: TerminalRegistryStrings[Symbol]!,
		Key: TerminalRegistryStrings[Key]!,
		Kind: TerminalRegistryStrings[Kind]! as TerminalPersistenceKind,
		ValueType: TerminalRegistryStrings[ValueType]! as TerminalPersistenceValueType,
		Default: TerminalRegistryStrings[Default]!,
		EnumValues: EnumValues.map((Each) => TerminalRegistryStrings[Each]!),
		Scope: TerminalRegistryStrings[Scope]!,
		Implemented: Implemented === 1,
		Owner: TerminalRegistryStrings[Owner]!,
		Upstream: TerminalRegistryStrings[Upstream]!,
	};
};"#,
	);

	let mut Shell_Order: Vec<usize> =
		(0..Common::Terminal::Table::Shell::Rows::Const.len()).collect();

	Shell_Order.sort_by(|Left, Right| {
		Common::Terminal::Table::Shell::Rows::Const[*Left]
			.ID
			.cmp(Common::Terminal::Table::Shell::Rows::Const[*Right].ID)
	});

	let mut Profile_Order: Vec<usize> =
		(0..Common::Terminal::Table::Profile::Rows::Const.len()).collect();

	Profile_Order.sort_by(|Left, Right| {
		Common::Terminal::Table::Profile::Rows::Const[*Left]
			.Name
			.cmp(Common::Terminal::Table::Profile::Rows::Const[*Right].Name)
	});

	let mut Environment_Order: Vec<usize> =
		(0..Common::Terminal::Table::Environment::Rows::Const.len()).collect();

	Environment_Order.sort_by(|Left, Right| {
		Common::Terminal::Table::Environment::Rows::Const[*Left]
			.Symbol
			.cmp(
				Common::Terminal::Table::Environment::Rows::Const[*Right]
					.Symbol,
			)
	});

	let mut PTY_Order: Vec<usize> =
		(0..Common::Terminal::Table::PTY::Rows::Const.len()).collect();

	PTY_Order.sort_by(|Left, Right| {
		Common::Terminal::Table::PTY::Rows::Const[*Left]
			.ID
			.cmp(Common::Terminal::Table::PTY::Rows::Const[*Right].ID)
	});

	let mut Persistence_Order: Vec<usize> =
		(0..Common::Terminal::Table::Persistence::Rows::Const.len()).collect();

	Persistence_Order.sort_by(|Left, Right| {
		Common::Terminal::Table::Persistence::Rows::Const[*Left]
			.ID
			.cmp(Common::Terminal::Table::Persistence::Rows::Const[*Right].ID)
	});

	Push_Order(&mut Out, "TerminalShellOrder", &Shell_Order);

	Push_Order(&mut Out, "TerminalProfileOrder", &Profile_Order);

	Push_Order(&mut Out, "TerminalEnvironmentOrder", &Environment_Order);

	Push_Order(&mut Out, "TerminalPTYOrder", &PTY_Order);

	Push_Order(&mut Out, "TerminalPersistenceOrder", &Persistence_Order);
	Out.push_str(
		r#"export type TerminalOperatingPlatform = "Windows" | "Unix";

export const ResolveTerminalPlatform = (
	Platform: string,
): TerminalOperatingPlatform => {
	const Normalized = Platform.trim().toLowerCase();

	return Normalized === "windows" ||
		Normalized === "win32" ||
		Normalized === "win"
		? "Windows"
		: "Unix";
};

export const TerminalPlatformMatches = (
	Required: TerminalPlatform,
	Platform: string,
): boolean =>
	Required === "Any" || Required === ResolveTerminalPlatform(Platform);

const FindTerminalRow = <Row,>(Rows: readonly Row[], Order: readonly number[], Key: string, Read: (Row: Row) => string): Row | undefined => {
	let Low = 0;
	let High = Order.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = Rows[Order[Middle]!]!;
		const Current = Read(Row);
		if (Current === Key) return Row;
		if (Current < Key) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
};

export const FindTerminalShellByID = (
	ID: string,
): TerminalShellRow | undefined => FindTerminalRow(TerminalShells, TerminalShellOrder, ID, (Each) => Each.ID);

export const FindTerminalShell = (
	Name: string,
): TerminalShellRow | undefined => {
	const Normalized = Name.trim().toLowerCase();

	return TerminalShells.find(
		(Each) =>
			Each.ID === Normalized || Each.Aliases.includes(Normalized),
	);
};

export const FindTerminalProfile = (
	Name: string,
): TerminalProfileRow | undefined => FindTerminalRow(TerminalProfiles, TerminalProfileOrder, Name, (Each) => Each.Name);

export const TerminalDefaultStepsFor = (
	Platform: TerminalOperatingPlatform,
): readonly TerminalDefaultStepRow[] =>
	TerminalDefaultSteps
		.filter(
			(Each) => Each.Platform === Platform && Each.Kind !== "Fallback",
		)
		.sort((First, Second) => First.Order - Second.Order);

export const TerminalFallbackFor = (
	Platform: TerminalOperatingPlatform,
): TerminalDefaultStepRow | undefined =>
	TerminalDefaultSteps.find(
		(Each) => Each.Platform === Platform && Each.Kind === "Fallback",
	);

export const FindTerminalEnvironmentRow = (
	Symbol: string,
): TerminalEnvironmentRow | undefined => FindTerminalRow(TerminalEnvironmentRows, TerminalEnvironmentOrder, Symbol, (Each) => Each.Symbol);

export const FindTerminalOSCRow = (
	Ps: number,
	Code: string,
): TerminalOSCRow | undefined =>
	TerminalOSCRows.find(
		(Each) =>
			Each.Ps === Ps && (Each.Code === Code || Each.LandCode === Code),
	);

export const FindTerminalPTYBackend = (
	ID: string,
): TerminalPTYBackendRow | undefined => FindTerminalRow(TerminalPTYBackends, TerminalPTYOrder, ID, (Each) => Each.ID);

export const FindTerminalPersistenceRow = (
	ID: string,
): TerminalPersistenceRow | undefined => FindTerminalRow(TerminalPersistenceRows, TerminalPersistenceOrder, ID, (Each) => Each.ID);"#,
	);

	Out.push_str("\n\nexport * from \"./TerminalRegistry/Constants.js\";\n");

	Out
}

/// Render the compact terminal OSC and shell-type constants module.
fn Render_TypeScript_Constants() -> String {
	let mut Out = String::from(
		"/**\n * # TerminalRegistry/Constants: generated terminal OSC and shell-type constants\n *\n * Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`.\n * Do not edit by hand. The main `TerminalRegistry.ts` projection re-exports this\n * module so existing consumers keep one import path; constant-only consumers import\n * this compact module directly.\n */\n\n",
	);

	let VSCodePs = Common::Terminal::Table::OSC::Rows::Const
		.iter()
		.find(|Each| Each.Protocol == Common::Terminal::OSC::Protocol::VSCode)
		.map(|Each| Each.Ps)
		.unwrap_or(633);

	let _ = write!(
		Out,
		"export const TerminalOSCPrefix = \"\\x1b]\";\n\nexport const TerminalOSCBell = \"\\x07\";\n\nexport const TerminalOSCVSCodePs = {};\n\nexport const TerminalOSCVSCodePrefix = \"\\x1b]{};\";\n\n",
		VSCodePs, VSCodePs
	);

	Out.push_str("export const TerminalOSCVSCodeCodes = {\n");

	for Each in Common::Terminal::Table::OSC::Rows::Const {
		if Each.Protocol == Common::Terminal::OSC::Protocol::VSCode {
			let _ =
				write!(Out, "\t{:?}: {},\n", Each.Action, Quote(Each.LandCode));
		}
	}

	Out.push_str("} as const;\n\n");

	let mut Pairs: Vec<(&'static str, u8)> = Vec::new();

	for Each in Common::Terminal::Table::Shell::Rows::Const {
		if let Some(Value) = Each.VanillaValue {
			for Key in Each.VanillaKeys {
				Pairs.push((*Key, Value));
			}
		}
	}

	Pairs.sort_by(|First, Second| First.0.cmp(Second.0));

	Out.push_str(
		"export const TerminalShellTypeValues: Readonly<Record<string, number>> = {\n",
	);

	for (Key, Value) in Pairs {
		let _ = write!(Out, "\t{}: {},\n", Key, Value);
	}

	Out.push_str("};\n");

	Out
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::BBTreeMap;
use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
