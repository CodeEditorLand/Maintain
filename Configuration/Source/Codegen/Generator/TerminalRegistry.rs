//! # Codegen::Generator::TerminalRegistry: project the terminal registry to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Terminal::Table` through `Common::Terminal::Validate::Table`,
//!   render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/TerminalRegistry.rs`,
//!   render the TypeScript projection
//!   `Element/Common/TypeScript/Generated/TerminalRegistry.ts`, write each only
//!   when its bytes differ and `DryRun` is false, and return whether any file
//!   changed.
//! - `MUST` derive every output from `Common::Terminal::Table` rows (mechanism:
//!   the render helpers read the table constants only).
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Projects static rows and lookup helpers; runtime profile resolution and
//!   environment merging stay in `Common::Terminal::{Resolve,Environment}`.

/// Emit the Rust and TypeScript terminal registry projections.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	Common::Terminal::Validate::Table().map_err(|Cause| {
		Enum::Manifest(format!("terminal registry: {Cause}"))
	})?;

	let RustText = Render_Rust();

	let TypeScriptText = Render_TypeScript();

	let Producer = "Maintain Codegen TerminalRegistry";

	let RustPath =
		"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs";

	let TypeScriptPath =
		"Element/Common/TypeScript/Generated/TerminalRegistry.ts";

	let mut Changed = Emit::Write::Fn(
		&LandRoot.join(RustPath),
		&RustText,
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Changed |= Emit::Write::Fn(
		&LandRoot.join(TypeScriptPath),
		&TypeScriptText,
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Ok(Changed)
}

fn Render_Rust() -> String {
	let mut Out = String::from(
		"//! # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence constants\n//!\n//! Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`;\n//! consume through `Common::Generated::TerminalRegistry`. Do not edit by hand.\n\n",
	);

	for Each in Common::Terminal::Table::ShellRows {
		Out.push_str(&format!(
			"/// `{}` ({}) shell family.\npub const Shell_{}:&str = {:?};\n\n",
			Each.ID, Each.UpstreamName, Each.Symbol, Each.ID
		));
	}

	for Each in Common::Terminal::Table::ProfileRows {
		Out.push_str(&format!(
			"/// `{}` profile.\npub const Profile_{}:&str = {:?};\n\n",
			Each.Name, Each.Symbol, Each.Name
		));
	}

	for Each in Common::Terminal::Table::OscRows {
		Out.push_str(&format!(
			"/// `{}` ({:?} {}).\npub const Osc_{}:&str = {:?};\n\n",
			Each.Format,
			Each.Protocol,
			Each.Ps,
			Each.Symbol,
			Each.Code
		));

		if Each.LandCode != Each.Code {
			Out.push_str(&format!(
				"/// Land parser code for `{}`.\npub const OscLand_{}:&str = {:?};\n\n",
				Each.Symbol, Each.Symbol, Each.LandCode
			));
		}
	}

	for Each in Common::Terminal::Table::EnvironmentRows {
		Out.push_str(&format!(
			"/// `{}` environment key ({:?}).\npub const Env_{}:&str = {:?};\n\n",
			Each.Key, Each.Kind, Each.Symbol, Each.Key
		));

		if Each.Kind == Common::Terminal::Environment::Kind::Set {
			Out.push_str(&format!(
				"/// Fixed value for `{}`.\npub const EnvValue_{}:&str = {:?};\n\n",
				Each.Symbol, Each.Symbol, Each.Value
			));
		}
	}

	for Each in Common::Terminal::Table::PtyRows {
		Out.push_str(&format!(
			"/// `{}` PTY backend ({:?}).\npub const Pty_{}:&str = {:?};\n\n",
			Each.ID, Each.Status, Each.Symbol, Each.ID
		));
	}

	for Each in Common::Terminal::Table::PersistenceRows {
		if !Each.Key.is_empty() {
			Out.push_str(&format!(
				"/// `{}` persistence key ({:?}).\npub const Setting_{}:&str = {:?};\n\n",
				Each.Key, Each.Kind, Each.Symbol, Each.Key
			));
		}
	}

	Out.push_str(&format!(
		"/// Number of shell rows.\npub const ShellCount:usize = {};\n\n/// Number of profile rows.\npub const ProfileCount:usize = {};\n\n/// Number of default-step rows.\npub const DefaultStepCount:usize = {};\n\n/// Number of environment rows.\npub const EnvironmentCount:usize = {};\n\n/// Number of OSC rows.\npub const OscCount:usize = {};\n\n/// Number of PTY backend rows.\npub const PtyCount:usize = {};\n\n/// Number of persistence rows.\npub const PersistenceCount:usize = {};\n",
		Common::Terminal::Table::ShellRows.len(),
		Common::Terminal::Table::ProfileRows.len(),
		Common::Terminal::Table::DefaultStepRows.len(),
		Common::Terminal::Table::EnvironmentRows.len(),
		Common::Terminal::Table::OscRows.len(),
		Common::Terminal::Table::PtyRows.len(),
		Common::Terminal::Table::PersistenceRows.len(),
	));

	Out
}

const TypeScriptPreamble:&str = r#"/**
 * # TerminalRegistry: generated terminal profile, shell, environment, OSC, PTY and persistence registry
 *
 * Projected from `Common::Terminal::Table` by `Maintain Codegen TerminalRegistry`.
 * Do not edit by hand.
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
	| "ArgsAfter"
	| "InitCommand"
	| "ZdotDir"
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

export const TerminalShells: readonly TerminalShellRow[] = [
"#;

const ProfilePreamble:&str = r#"];

export type TerminalProfileSource =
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

export const TerminalProfiles: readonly TerminalProfileRow[] = [
"#;

const DefaultStepPreamble:&str = r#"];

export type TerminalDefaultStepKind =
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

export const TerminalDefaultSteps: readonly TerminalDefaultStepRow[] = [
"#;

const EnvironmentPreamble:&str = r#"];

export type TerminalEnvironmentKind = "StripPrefix" | "Set" | "Dynamic" | "Gate";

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

export const TerminalEnvironmentRows: readonly TerminalEnvironmentRow[] = [
"#;

const OscPreamble:&str = r#"];

export type TerminalOscProtocol =
	| "FinalTerm"
	| "VSCode"
	| "ITerm"
	| "SetCwd"
	| "SetWindowsFriendlyCwd";

export type TerminalOscAction =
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
	| "SetWindowsFriendlyCwd";

export type TerminalOscNonce = "None" | "Optional" | "Required";

export interface TerminalOscRow {
	readonly Protocol: TerminalOscProtocol;

	readonly Ps: number;

	readonly Code: string;

	readonly LandCode: string;

	readonly Symbol: string;

	readonly Action: TerminalOscAction;

	readonly Format: string;

	readonly LandFormat: string;

	readonly Nonce: TerminalOscNonce;

	readonly Handled: boolean;

	readonly Upstream: string;
}

export const TerminalOscRows: readonly TerminalOscRow[] = [
"#;

const PtyPreamble:&str = r#"];

export type TerminalPtyStatus = "Implemented" | "UpstreamOnly" | "Removed";

export interface TerminalPtyBackendRow {
	readonly ID: string;

	readonly Symbol: string;

	readonly Status: TerminalPtyStatus;

	readonly Platforms: TerminalPlatform;

	readonly Owner: string;

	readonly Spawn: string;

	readonly Upstream: string;
}

export const TerminalPtyBackends: readonly TerminalPtyBackendRow[] = [
"#;

const PersistencePreamble:&str = r#"];

export type TerminalPersistenceKind =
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

export const TerminalPersistenceRows: readonly TerminalPersistenceRow[] = [
"#;

const TypeScriptSuffix:&str = r#"];

export type TerminalOperatingPlatform = "Windows" | "Unix";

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

export const FindTerminalShellByID = (
	ID: string,
): TerminalShellRow | undefined =>
	TerminalShells.find((Each) => Each.ID === ID);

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
): TerminalProfileRow | undefined =>
	TerminalProfiles.find((Each) => Each.Name === Name);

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
): TerminalEnvironmentRow | undefined =>
	TerminalEnvironmentRows.find((Each) => Each.Symbol === Symbol);

export const FindTerminalOscRow = (
	Ps: number,
	Code: string,
): TerminalOscRow | undefined =>
	TerminalOscRows.find(
		(Each) =>
			Each.Ps === Ps && (Each.Code === Code || Each.LandCode === Code),
	);

export const FindTerminalPtyBackend = (
	ID: string,
): TerminalPtyBackendRow | undefined =>
	TerminalPtyBackends.find((Each) => Each.ID === ID);

export const FindTerminalPersistenceRow = (
	ID: string,
): TerminalPersistenceRow | undefined =>
	TerminalPersistenceRows.find((Each) => Each.ID === ID);
"#;

fn Quote(Value:&str) -> String { format!("{:?}", Value) }

fn List(Values:&[&str]) -> String {
	Values
		.iter()
		.map(|Each| Quote(Each))
		.collect::<Vec<String>>()
		.join(", ")
}

fn Render_TypeScript() -> String {
	let mut Out = String::from(TypeScriptPreamble);

	for Each in Common::Terminal::Table::ShellRows {
		let Integration = match Each.Integration {
			Some(Value) => format!(
				"{{ Script: {}, Kind: {} }}",
				Quote(Value.Script),
				Quote(&format!("{:?}", Value.Kind))
			),

			None => String::from("null"),
		};

		Out.push_str(&format!(
			"\t{{ ID: {}, Symbol: {}, UpstreamName: {}, Family: {}, VanillaValue: {}, VanillaKeys: [{}], LandType: {}, ProfileName: {}, Aliases: [{}], Executables: [{}], WindowsExecutables: [{}], EnvironmentFirst: {}, GitBashProbe: {}, Integration: {}, Upstream: {} }},\n",
			Quote(Each.ID),
			Quote(Each.Symbol),
			Quote(Each.UpstreamName),
			Quote(&format!("{:?}", Each.Family)),
			match Each.VanillaValue {
				Some(Value) => Value.to_string(),
				None => String::from("null"),
			},
			List(Each.VanillaKeys),
			Quote(&format!("{:?}", Each.LandType)),
			Quote(Each.ProfileName),
			List(Each.Aliases),
			List(Each.Executables),
			List(Each.WindowsExecutables),
			match Each.EnvironmentFirst {
				Some(Value) => Quote(Value),
				None => String::from("null"),
			},
			Each.GitBashProbe,
			Integration,
			Quote(Each.Upstream),
		));
	}

	Out.push_str(ProfilePreamble);

	for Each in Common::Terminal::Table::ProfileRows {
		let Environment = Each
			.Environment
			.iter()
			.map(|(Key, Value)| format!("[{}, {}]", Quote(Key), Quote(Value)))
			.collect::<Vec<String>>()
			.join(", ");

		Out.push_str(&format!(
			"\t{{ Name: {}, Symbol: {}, Platform: {}, Source: {}, Shell: {}, Executables: [{}], Args: [{}], Environment: [{}], AutoDetected: {}, Upstream: {} }},\n",
			Quote(Each.Name),
			Quote(Each.Symbol),
			Quote(&format!("{:?}", Each.Platform)),
			Quote(&format!("{:?}", Each.Source)),
			Quote(Each.Shell),
			List(Each.Executables),
			List(Each.Args),
			Environment,
			Each.AutoDetected,
			Quote(Each.Upstream),
		));
	}

	Out.push_str(DefaultStepPreamble);

	for Each in Common::Terminal::Table::DefaultStepRows {
		Out.push_str(&format!(
			"\t{{ Platform: {}, Order: {}, Kind: {}, Value: {}, Profile: {}, Name: {}, Upstream: {} }},\n",
			Quote(&format!("{:?}", Each.Platform)),
			Each.Order,
			Quote(&format!("{:?}", Each.Kind)),
			Quote(Each.Value),
			Quote(Each.Profile),
			Quote(Each.Name),
			Quote(Each.Upstream),
		));
	}

	Out.push_str(EnvironmentPreamble);

	for Each in Common::Terminal::Table::EnvironmentRows {
		Out.push_str(&format!(
			"\t{{ Key: {}, Symbol: {}, Value: {}, Kind: {}, Layer: {}, Platform: {}, Implemented: {}, Upstream: {} }},\n",
			Quote(Each.Key),
			Quote(Each.Symbol),
			Quote(Each.Value),
			Quote(&format!("{:?}", Each.Kind)),
			Quote(&format!("{:?}", Each.Layer)),
			Quote(&format!("{:?}", Each.Platform)),
			Each.Implemented,
			Quote(Each.Upstream),
		));
	}

	Out.push_str(OscPreamble);

	for Each in Common::Terminal::Table::OscRows {
		Out.push_str(&format!(
			"\t{{ Protocol: {}, Ps: {}, Code: {}, LandCode: {}, Symbol: {}, Action: {}, Format: {}, LandFormat: {}, Nonce: {}, Handled: {}, Upstream: {} }},\n",
			Quote(&format!("{:?}", Each.Protocol)),
			Each.Ps,
			Quote(Each.Code),
			Quote(Each.LandCode),
			Quote(Each.Symbol),
			Quote(&format!("{:?}", Each.Action)),
			Quote(Each.Format),
			Quote(Each.LandFormat),
			Quote(&format!("{:?}", Each.Nonce)),
			Each.Handled,
			Quote(Each.Upstream),
		));
	}

	Out.push_str(PtyPreamble);

	for Each in Common::Terminal::Table::PtyRows {
		Out.push_str(&format!(
			"\t{{ ID: {}, Symbol: {}, Status: {}, Platforms: {}, Owner: {}, Spawn: {}, Upstream: {} }},\n",
			Quote(Each.ID),
			Quote(Each.Symbol),
			Quote(&format!("{:?}", Each.Status)),
			Quote(&format!("{:?}", Each.Platforms)),
			Quote(Each.Owner),
			Quote(Each.Spawn),
			Quote(Each.Upstream),
		));
	}

	Out.push_str(PersistencePreamble);

	for Each in Common::Terminal::Table::PersistenceRows {
		Out.push_str(&format!(
			"\t{{ ID: {}, Symbol: {}, Key: {}, Kind: {}, ValueType: {}, Default: {}, EnumValues: [{}], Scope: {}, Implemented: {}, Owner: {}, Upstream: {} }},\n",
			Quote(Each.ID),
			Quote(Each.Symbol),
			Quote(Each.Key),
			Quote(&format!("{:?}", Each.Kind)),
			Quote(&format!("{:?}", Each.ValueType)),
			Quote(Each.Default),
			List(Each.EnumValues),
			Quote(Each.Scope),
			Each.Implemented,
			Quote(Each.Owner),
			Quote(Each.Upstream),
		));
	}

	Out.push_str(TypeScriptSuffix);

	let VSCodePs = Common::Terminal::Table::OscRows
		.iter()
		.find(|Each| {
			Each.Protocol == Common::Terminal::Osc::Protocol::VSCode
		})
		.map(|Each| Each.Ps)
		.unwrap_or(633);

	Out.push_str(&format!(
		"\nexport const TerminalOscPrefix = \"\\x1b]\";\n\nexport const TerminalOscBell = \"\\x07\";\n\nexport const TerminalOscVSCodePs = {};\n\nexport const TerminalOscVSCodePrefix = \"\\x1b]{};\";\n",
		VSCodePs, VSCodePs
	));

	Out.push_str("\nexport const TerminalOscVSCodeCodes = {\n");

	for Each in Common::Terminal::Table::OscRows {
		if Each.Protocol == Common::Terminal::Osc::Protocol::VSCode {
			Out.push_str(&format!(
				"\t{:?}: {},\n",
				Each.Action,
				Quote(Each.LandCode)
			));
		}
	}

	Out.push_str("} as const;\n");

	let mut Pairs:Vec<(&'static str, u8)> = Vec::new();

	for Each in Common::Terminal::Table::ShellRows {
		if let Some(Value) = Each.VanillaValue {
			for Key in Each.VanillaKeys {
				Pairs.push((*Key, Value));
			}
		}
	}

	Pairs.sort_by(|First, Second| First.0.cmp(Second.0));

	Out.push_str(
		"\nexport const TerminalShellTypeValues: Readonly<Record<string, number>> = {\n",
	);

	for (Key, Value) in Pairs {
		Out.push_str(&format!("\t{}: {},\n", Key, Value));
	}

	Out.push_str("};\n");

	Out
}

use std::path::Path;

use crate::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};
