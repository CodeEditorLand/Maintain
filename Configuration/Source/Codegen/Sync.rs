//! # Codegen::Sync: emit the handler registry and the channel mirrors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: scan the handler symbols
//!   and the IPC registry tables, render the handler registry, the Sky channel
//!   mirror, the Sky event mirror, the channel mirror, the route mirror, the
//!   define mirror and the stub mirror, write them unless `DryRun`, and return
//!   whether any changed.
//! - `MUST` derive each wire and channel name once from the single source table
//!   (mechanism: `ScanRows` with the declared aliases).
//! - `MUST` fail on an unreadable source file or an empty scan rather than skip
//!   it (mechanism: `fs::read_to_string` and empty-row check mapped to
//!   `Enum::Manifest`).
//! - `MUST` print every channel with emitters but no listener, or a listener
//!   but no emitter, as a warning without dropping it (mechanism: `Warn`).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `match DryRun`).
//!
//! ## Limits
//!
//! - Does not verify the generated TypeScript compiles.
//! - Does not scan `Target`, `node_modules`, `.git` or `Generated` trees
//!   (mechanism: `Keep`).
//! - Does not add or repair a missing channel or listener; it only warns.
//!
//! Implementation detail: `Handler`, `Channel` and `Catalog` are the local
//! JSON shapes, and all private helpers (`Scan*`, `Render*`, `Wire`, `Walk`,
//! `Keep`, `Warn`, `Compile`, `Relative`) and the module constants are used
//! by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;
use regex::Regex;
use serde::Serialize;

use crate::{
	Codegen::Emit,
	Runtime::{
		Error::{Enum, Result::Type},
		Walk::Entry::Struct as Entry,
	},
};
use super::Show;

/// The directory the IPC handlers live in.
const Handlers:&str =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

/// The Mountain source tree the channel scan reads.
const Mountain:&str = "Element/Mountain/Configuration/Source";

/// The Vine source tree the channel scan reads.
const Vine:&str = "Element/Vine/Configuration/Source";

/// The Sky source tree the channel scan reads.
const Sky:&str = "Element/Sky/Source";

/// The generated handler registry.
const Registry:&str =
	"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json";

/// The generated Sky channel mirror.
const Channels:&str = "Element/Sky/Source/Function/Generated/SkyChannels.ts";

/// The single source of truth for the Sky event registry.
const SkyEventSource:&str =
	"Element/Common/Configuration/Source/IPC/SkyEvent.rs";

/// The generated TypeScript mirror of the Sky event registry.
const SkyEventMirror:&str = "Element/Wind/Source/IPC/SkyEvent.ts";

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
const ChannelSource:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// The generated TypeScript mirror of the channel registry.
const ChannelMirror:&str = "Element/Wind/Source/IPC/Channel.ts";

/// The generated TypeScript mirror of the channel route metadata.
const ChannelRouteMirror:&str = "Element/Wind/Source/IPC/ChannelRouteMap.ts";

/// The single source of truth for the channel stub table.
const StubSource:&str =
	"Element/Common/Configuration/Source/IPC/ChannelStub.rs";

/// The generated TypeScript mirror of the channel stub table.
const StubMirror:&str = "Element/Wind/Source/IPC/ChannelStubMap.ts";

/// The single source of truth for the build-time define vocabulary.
const DefineSource:&str = "Element/Common/Configuration/Source/Build/Define.rs";

/// The generated TypeScript mirror of the define vocabulary.
const DefineMirror:&str = "Element/Wind/Source/Configuration/Defines.ts";

/// The one channel whose TypeScript property spelling differs from its Rust
/// variant while binding the same wire (`Channel.rs`'s own test declares it).
const ChannelAliases:&[(&str, &str)] =
	&[("LanguagesGetEncodedLanguageID", "LanguagesGetEncodedLanguageId")];

/// The one Sky event whose TypeScript spelling differs from its Rust variant
/// while binding the same wire (`SkyEvent.rs`'s own test declares it).
const SkyEventAliases:&[(&str, &str)] =
	&[("TerminalProcessID", "TerminalProcessId")];

/// One `handle_*` symbol the IPC codegen will pick up.
#[derive(Debug, Clone, Serialize)]
struct Handler {
	/// The Rust function name, including the `handle_` prefix.
	FunctionName:String,

	/// The wire name the router matches.
	WireName:String,

	/// The source file path relative to the Land root.
	File:String,
}

/// One `sky://` channel and the sides that use it.
#[derive(Debug, Clone, Serialize)]
struct Channel {
	/// The `sky://` channel address.
	Name:String,

	/// The Mountain or Vine files that emit the channel.
	EmittedFrom:Vec<String>,

	/// Whether Sky has a listener for the channel.
	ListenedFromSky:bool,
}

/// The registry document, in the order the Node script wrote it.
#[derive(Debug, Serialize)]
struct Catalog<'a> {
	/// The generator that wrote this file, so a reader knows its source
	/// without trusting a comment elsewhere.
	Source:&'static str,

	/// The number of handler rows.
	Total:usize,

	/// The handler rows in wire-name order.
	Handlers:&'a [Handler],
}

/// Emit the handler registry, the Sky channel mirror and the Sky event mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source tree cannot be read, a scan yields
/// no rows, or a generated file cannot be rendered or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Found = ScanHandlers(LandRoot)?;

	let Named = ScanChannels(LandRoot)?;

	let SkyEvents = ScanSkyEvents(LandRoot)?;

	let Channels_ = ScanChannelRows(LandRoot)?;

	let (RouteAliases, RoutePredicates) = ScanRouteRows(LandRoot)?;

	let Defines_ = ScanDefineRows(LandRoot)?;

	let Stubs_ = ScanStubRows(LandRoot)?;

	let RegistryText = RenderRegistry(&Found)?;

	let ChannelText = RenderChannels(&Named)?;

	let SkyEventText = super::Table::Render(
		"Element/Common/Configuration/Source/IPC/SkyEvent.rs",
		&SkyEvents,
		"Readonly<Record<string, `sky://${string}`>>",
	);

	let ChannelMirrorText = super::Table::Render(
		"Element/Common/Configuration/Source/IPC/Channel.rs",
		&Channels_,
		"Readonly<Record<string, string>>",
	);

	let RouteText = RenderRoute(&RouteAliases, &RoutePredicates);

	let DefineText = RenderDefines(&Defines_);

	let StubText = RenderStubMap(&Stubs_);

	let RegistryAt = LandRoot.join(Registry);

	let ChannelAt = LandRoot.join(Channels);

	let SkyEventAt = LandRoot.join(SkyEventMirror);

	let ChannelMirrorAt = LandRoot.join(ChannelMirror);

	let RouteAt = LandRoot.join(ChannelRouteMirror);

	let DefineAt = LandRoot.join(DefineMirror);

	let StubAt = LandRoot.join(StubMirror);

	let RegistryEmit = Emit::Struct {
		Changed:super::Table::Differs(&RegistryAt, RegistryText.as_bytes())?,

		Path:RegistryAt.clone(),
	};

	let ChannelEmit = Emit::Struct {
		Changed:super::Table::Differs(&ChannelAt, ChannelText.as_bytes())?,

		Path:ChannelAt.clone(),
	};

	let SkyEventEmit = Emit::Struct {
		Changed:super::Table::Differs(&SkyEventAt, SkyEventText.as_bytes())?,

		Path:SkyEventAt.clone(),
	};

	let ChannelMirrorEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&ChannelMirrorAt,
			ChannelMirrorText.as_bytes(),
		)?,

		Path:ChannelMirrorAt.clone(),
	};

	let RouteEmit = Emit::Struct {
		Changed:super::Table::Differs(&RouteAt, RouteText.as_bytes())?,

		Path:RouteAt.clone(),
	};

	let DefineEmit = Emit::Struct {
		Changed:super::Table::Differs(&DefineAt, DefineText.as_bytes())?,

		Path:DefineAt.clone(),
	};

	let StubEmit = Emit::Struct {
		Changed:super::Table::Differs(&StubAt, StubText.as_bytes())?,

		Path:StubAt.clone(),
	};

	match DryRun {
		true => {},

		false => {
			super::Table::Write(&RegistryAt, &RegistryText)?;

			super::Table::Write(&ChannelAt, &ChannelText)?;

			super::Table::Write(&SkyEventAt, &SkyEventText)?;

			super::Table::Write(&ChannelMirrorAt, &ChannelMirrorText)?;

			super::Table::Write(&RouteAt, &RouteText)?;

			super::Table::Write(&DefineAt, &DefineText)?;

			super::Table::Write(&StubAt, &StubText)?;
		},
	}

	let HandlerChanged = Show::Fn("sync-handlers", &[RegistryEmit]);

	let ChannelChanged = Show::Fn("sync-channels", &[ChannelEmit]);

	let SkyEventChanged = Show::Fn("sync-sky-events", &[SkyEventEmit]);

	let ChannelMirrorChanged =
		Show::Fn("sync-channel-mirror", &[ChannelMirrorEmit]);

	let RouteChanged = Show::Fn("sync-channel-route", &[RouteEmit]);

	let DefineChanged = Show::Fn("sync-defines", &[DefineEmit]);

	let StubChanged = Show::Fn("sync-channel-stub", &[StubEmit]);

	Warn(&Named);

	Ok(HandlerChanged
		|| ChannelChanged
		|| SkyEventChanged
		|| ChannelMirrorChanged
		|| RouteChanged
		|| DefineChanged
		|| StubChanged)
}

/// Every `Variant => "wire",` row of a Rust registry table, applying the
/// declared TypeScript aliases.
fn ScanChannelRows(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	ScanRows(
		&LandRoot.join(ChannelSource),
		r#"(?m)^\s*([A-Za-z0-9_]+)\s*=>\s*"([^"]+)",\s*$"#,
		ChannelAliases,
		"channel",
	)
}

/// Every `("channel", "prefix"),` alias and `"prefix",` predicate entry in
/// the `Route` module of `Common/.../IPC/Channel.rs`.
fn ScanRouteRows(LandRoot:&Path) -> Type<(Vec<(String, String)>, Vec<String>)> {
	let At = LandRoot.join(ChannelSource);

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let AliasBlock = Compile(
		r#"(?s)pub\s+const\s+Alias\s*:\s*&\[\(&str,\s*&str\)\]\s*=\s*&\[(.*?)\];"#,
	)?;

	let AliasRow = Compile(r#"\("([A-Za-z0-9_]+)",\s*"([A-Za-z0-9_]+)"\)"#)?;

	let PredicateBlock = Compile(
		r#"(?s)pub\s+const\s+Predicate\s*:\s*&\[&str\]\s*=\s*&\[(.*?)\];"#,
	)?;

	let PredicateRow = Compile(r#""([A-Za-z0-9_]+)""#)?;

	let AliasText = M!(AliasBlock
		.captures(&Text)
		.map(|Capture| Capture[1].to_string())
		|> Default);

	let PredicateText = M!(PredicateBlock
		.captures(&Text)
		.map(|Capture| Capture[1].to_string())
		|> Default);

	let Aliases:Vec<(String, String)> = AliasRow
		.captures_iter(&AliasText)
		.map(|Capture| (Capture[1].to_string(), Capture[2].to_string()))
		.collect();

	let Predicates:Vec<String> = PredicateRow
		.captures_iter(&PredicateText)
		.map(|Capture| Capture[1].to_string())
		.collect();

	if Aliases.is_empty() || Predicates.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no route metadata rows found",
			At.display()
		)));
	}

	Ok((Aliases, Predicates))
}

/// Render the channel route metadata mirror as TypeScript.
fn RenderRoute(Aliases:&[(String, String)], Predicates:&[String]) -> String {
	let mut Out = String::new();

	Out.push_str("// AUTOGENERATED by Maintain Codegen Sync -- DO NOT EDIT.\n");

	Out.push_str("// TS mirror of the `Route` module in ");

	Out.push_str(ChannelSource);

	Out.push_str(
		" (single source of truth; add entries there, never here).\n\n",
	);

	Out.push_str(
		"export const ChannelRouteAlias: Readonly<Record<string, string>> = \
		 {\n",
	);

	for (Channel, Prefix) in Aliases {
		Out.push_str(&format!("	{Channel}: \"{Prefix}\",\n\n"));
	}

	Out.push_str("};\n\n");

	Out.push_str(
		"export const RoutePredicatePrefixes: readonly string[] = [\n",
	);

	for Prefix in Predicates {
		Out.push_str(&format!("	\"{Prefix}\",\n\n"));
	}

	Out.push_str("];\n");

	Out
}

/// Every `("define", "Env", "Default", "Kind"),` row of `Build/Define.rs`.
fn ScanDefineRows(
	LandRoot:&Path,
) -> Type<Vec<(String, String, String, String)>> {
	let At = LandRoot.join(DefineSource);

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Row = Compile(
		r#"(?m)^\s*\("([^"]+)",\s*"([^"]+)",\s*"([^"]*)",\s*"([A-Za-z]+)"\),\s*$"#,
	)?;

	let Rows:Vec<(String, String, String, String)> = Row
		.captures_iter(&Text)
		.map(|Capture| {
			(
				Capture[1].to_string(),
				Capture[2].to_string(),
				Capture[3].to_string(),
				Capture[4].to_string(),
			)
		})
		.collect();

	if Rows.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no define rows found",
			At.display()
		)));
	}

	Ok(Rows)
}

/// Render the build-time define mirror (table + resolver) as TypeScript.
fn RenderDefines(Rows:&[(String, String, String, String)]) -> String {
	let mut Out = String::new();

	Out.push_str("// AUTOGENERATED by Maintain Codegen Sync -- DO NOT EDIT.\n");

	Out.push_str("// TS mirror of `Build::Define::Table` in ");

	Out.push_str(DefineSource);

	Out.push_str(
		" (single source of truth; add entries there, never here).\n\n",
	);

	Out.push_str("export type DefineKind = \"Dev\" | \"Build\" | \"Env\";\n\n");

	Out.push_str("export const DefineTable: ReadonlyArray<{\n");

	Out.push_str("\tDefine: string;\n");

	Out.push_str("\tEnv: string;\n");

	Out.push_str("\tDefault: string;\n");

	Out.push_str("\tKind: DefineKind;\n");

	Out.push_str("}> = [\n");

	for (Define, Env, Default, Kind) in Rows {
		Out.push_str(&format!(
			"\t{{ Define: \"{Define}\", Env: \"{Env}\", Default: \
			 \"{Default}\", Kind: \"{Kind}\" }},\n"
		));
	}

	Out.push_str("];\n\n");

	Out.push_str(concat!(
		"/** Resolve the define vocabulary to esbuild/Vite `define` values. \
		 */\n",
		"export function ResolveDefines(\n",
		"\tEnv: Readonly<Record<string, string | undefined>>,\n",
		"): Record<string, string> {\n",
		"\tconst Out: Record<string, string> = {};\n\n",
		"\tfor (const Row of DefineTable) {\n",
		"\t\tconst Value = Env[Row.Env];\n\n",
		"\t\tif (Row.Kind === \"Dev\") {\n",
		"\t\t\tOut[Row.Define] = JSON.stringify(\n",
		"\t\t\t\tValue !== \"production\" || Env[\"TAURI_ENV_DEBUG\"] === \
		 \"true\",\n",
		"\t\t\t);\n",
		"\t\t} else if (Row.Kind === \"Build\") {\n",
		"\t\t\tOut[Row.Define] = JSON.stringify(\n",
		"\t\t\t\t`${Value === \"production\" ? \"PRODUCTION\" : \
		 \"DEVELOPMENT\"}-${Env[\"Increment\"] ?? \"Unversioned\"}`,\n",
		"\t\t\t);\n",
		"\t\t} else {\n",
		"\t\t\tOut[Row.Define] = JSON.stringify(Value ?? Row.Default);\n",
		"\t\t}\n",
		"\t}\n\n",
		"\treturn Out;\n",
		"}\n",
	));

	Out
}

/// Every `("channel", r#"<json>"#),` row of `IPC/ChannelStub.rs`.
fn ScanStubRows(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	let At = LandRoot.join(StubSource);

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	// `(?ms)`: a row may wrap over several lines (the table is rustfmt'd, so
	// a long channel id puts the JSON on its own line); `.*?` without `s`
	// silently skipped every wrapped row and the mirror lost those stubs.
	let Row = Compile(
		r##"(?ms)^\s*\(\s*"([A-Za-z0-9_]+)",\s*r#"\{(?:.|\n)*?\}"#\s*,?\s*\),\s*$"##,
	)?;

	let Rows:Vec<(String, String)> = Row
		.captures_iter(&Text)
		.map(|Capture| (Capture[1].to_string(), Capture[0].to_string()))
		.map(|(Channel, Line)| {
			let Start = Line.find("r#\"").map(|At| At + 3).unwrap_or(0);

			let End = Line.rfind("\"#").unwrap_or(Line.len());

			(Channel, Line[Start..End].to_string())
		})
		.collect();

	if Rows.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no stub rows found",
			At.display()
		)));
	}

	Ok(Rows)
}

/// Render the channel stub mirror (rows + sentinel-hydrating loader).
fn RenderStubMap(Rows:&[(String, String)]) -> String {
	let mut Out = String::new();

	Out.push_str("// AUTOGENERATED by Maintain Codegen Sync -- DO NOT EDIT.\n");

	Out.push_str("// TS mirror of `IPC::ChannelStub::Table` in ");

	Out.push_str(StubSource);

	Out.push_str(
		" (single source of truth; add entries there, never here).\n\n",
	);

	Out.push_str(
		"export type StubRow = { Channel: string; Methods: Record<string, \
		 unknown> };\n\n",
	);

	Out.push_str("export const StubRows: ReadonlyArray<StubRow> = [\n");

	for (Channel, Methods) in Rows {
		Out.push_str(&format!(
			"\t{{ Channel: \"{Channel}\", Methods: {Methods} }},\n"
		));
	}

	Out.push_str("];\n\n");

	Out.push_str(concat!(
		"/** Turn `{\"__Stub\":\"Undefined\"}` / \
		 `{\"__Stub\":\"Resolved\",\"Value\":…}` back \n",
		" * into `undefined` and a settled Promise. */\n",
		"function HydrateValue(Value: unknown): unknown {\n",
		"\tif (Value === null || typeof Value !== \"object\") return \
		 Value;\n\n",
		"\tif (Array.isArray(Value)) return Value.map(HydrateValue);\n\n",
		"\tconst Obj = Value as Record<string, unknown>;\n\n",
		"\tif (Obj[\"__Stub\"] === \"Undefined\") return undefined;\n\n",
		"\tif (Obj[\"__Stub\"] === \"Resolved\") return \
		 Promise.resolve(HydrateValue(Obj[\"Value\"]));\n\n",
		"\tconst Out: Record<string, unknown> = {};\n\n",
		"\tfor (const [Key, Each] of Object.entries(Obj)) Out[Key] = \
		 HydrateValue(Each);\n\n",
		"\treturn Out;\n",
		"}\n\n",
		"/** The hydrated stub table: channel id → method → value. */\n",
		"export function HydrateStub(\n",
		"\tRows: ReadonlyArray<StubRow> = StubRows,\n",
		"): Record<string, Record<string, unknown>> {\n",
		"\tconst Out: Record<string, Record<string, unknown>> = {};\n\n",
		"\tfor (const Row of Rows) {\n",
		"\t\tOut[Row.Channel] = HydrateValue(Row.Methods) as Record<string, \
		 unknown>;\n",
		"\t}\n\n",
		"\treturn Out;\n",
		"}\n",
	));

	Out
}

/// Every `Variant => "sky://...",` row of `Common/.../IPC/SkyEvent.rs`.
fn ScanSkyEvents(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	ScanRows(
		&LandRoot.join(SkyEventSource),
		r#"(?m)^\s*([A-Za-z0-9_]+)\s*=>\s*"(sky://[^"]+)",\s*$"#,
		SkyEventAliases,
		"Sky event",
	)
}

/// Scan one Rust registry table into `(TypeScriptName, wire)` rows.
fn ScanRows(
	At:&Path,

	Pattern:&str,

	Aliases:&[(&str, &str)],

	Label:&str,
) -> Type<Vec<(String, String)>> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Pattern = Compile(Pattern)?;

	let mut Out:Vec<(String, String)> = Vec::new();

	for Capture in Pattern.captures_iter(&Text) {
		let Rust = Capture[1].to_string();

		let Name = Aliases
			.iter()
			.find(|(RustName, _)| *RustName == Rust)
			.map(|(_, TsName)| (*TsName).to_string())
			.unwrap_or(Rust);

		Out.push((Name, Capture[2].to_string()));
	}

	if Out.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no {Label} rows found",
			At.display()
		)));
	}

	Ok(Out)
}

/// Every `handle_*` symbol the IPC codegen will pick up.
fn ScanHandlers(LandRoot:&Path) -> Type<Vec<Handler>> {
	let Directory = LandRoot.join(Handlers);

	let Pattern = Compile(r"pub\s+async\s+fn\s+(handle_[a-zA-Z0-9_]+)\s*\(")?;

	let Paths = Walk(&Directory);

	// Every file is its own read and regex pass, so the scan runs on the pool
	// and the handler list is merged in walk order before the stable sort.
	let PerFile:Vec<Vec<Handler>> = crate::Runtime::Pool::Fn(
		&Paths,
		|At:&PathBuf| -> Type<Vec<Handler>> {
			match (At).extension().and_then(|Each| Each.to_str()) {
				Some("rs") => {},

				_ => return Ok(Vec::new()),
			}

			// A file that exists and cannot be read is a failure, not a
			// skip: continuing would report a set missing whatever that file
			// declares, and a drift check would then pass on a lie.
			let Text = fs::read_to_string(At).map_err(|Cause| {
				Enum::Manifest(format!("{}: {}", At.display(), Cause))
			})?;

			let mut Out:Vec<Handler> = Vec::new();

			for Capture in Pattern.captures_iter(&Text) {
				let Function = Capture[1].to_string();

				Out.push(Handler {
					File:Relative(LandRoot, At),
					WireName:Wire(&Function),
					FunctionName:Function,
				});
			}

			Ok(Out)
		},
	)?;

	let mut Out:Vec<Handler> = PerFile.into_iter().flatten().collect();

	Out.sort_by(|Left, Right| Left.WireName.cmp(&Right.WireName));

	Ok(Out)
}

/// Every `sky://` channel and the sides that use it.
fn ScanChannels(LandRoot:&Path) -> Type<Vec<Channel>> {
	let Emitted = Compile(
		r#"(?:Emit\w*|emit_str|emit)\s*\(\s*\x22(sky://[^\x22]+)\x22"#,
	)?;

	let Listen =
		Compile(r#"(?:listen|Register)\s*\(\s*\x22(sky://[^\x22]+)\x22"#)?;

	let SkyEventRef = Compile(r#"SkyEvent\.([A-Za-z0-9_]+)"#)?;

	let SkyEvents = ScanSkyEvents(LandRoot)?;

	// Each file is read and scanned on the pool; the per-file captures are
	// merged below in walk order, so each channel's emitter list keeps the
	// order the sequential scan produced.
	let MountainPaths = {
		let mut Paths = Walk(&LandRoot.join(Mountain));

		Paths.extend(Walk(&LandRoot.join(Vine)));

		Paths
	};

	let MountainFound:Vec<Vec<(String, String)>> = crate::Runtime::Pool::Fn(
		&MountainPaths,
		|At:&PathBuf| -> Type<Vec<(String, String)>> {
			match (At).extension().and_then(|Each| Each.to_str()) {
				Some("rs") => {},

				_ => return Ok(Vec::new()),
			}

			// A file that exists and cannot be read is a failure, not a
			// skip: continuing would report a set missing whatever that
			// file declares, and a drift check would then pass on a lie.
			let Text = fs::read_to_string(At).map_err(|Cause| {
				Enum::Manifest(format!("{}: {}", At.display(), Cause))
			})?;

			let Path = Relative(LandRoot, At);

			let mut Out:Vec<(String, String)> = Vec::new();

			for Capture in Emitted.captures_iter(&Text) {
				Out.push((Capture[1].to_string(), Path.clone()));
			}

			Ok(Out)
		},
	)?;

	let SkyPaths = Walk(&LandRoot.join(Sky));

	let SkyFound:Vec<Vec<String>> = crate::Runtime::Pool::Fn(
		&SkyPaths,
		move |At:&PathBuf| -> Type<Vec<String>> {
			match (At).extension().and_then(|Each| Each.to_str()) {
				Some("ts") | Some("tsx") => {},

				_ => return Ok(Vec::new()),
			}

			// A file that exists and cannot be read is a failure, not a skip:
			// continuing would report a set missing whatever that file
			// declares, and a drift check would then pass on a lie.
			let Text = fs::read_to_string(At).map_err(|Cause| {
				Enum::Manifest(format!("{}: {}", At.display(), Cause))
			})?;

			let Code:String = Text
				.lines()
				.filter(|Line| {
					let Trimmed = Line.trim_start();

					!Trimmed.starts_with("//")
						&& !Trimmed.starts_with('*')
						&& !Trimmed.starts_with("/*")
				})
				.collect::<Vec<_>>()
				.join("\n");

			let mut Out:Vec<String> = Vec::new();

			for Capture in Listen.captures_iter(&Code) {
				Out.push(Capture[1].to_string());
			}

			for Capture in SkyEventRef.captures_iter(&Code) {
				let Name = &Capture[1];

				if let Some((_, Wire)) =
					SkyEvents.iter().find(|(Each, _)| Each == Name)
				{
					Out.push(Wire.clone());
				}
			}

			Ok(Out)
		},
	)?;

	let mut Found:BBTreeMap<String, Channel> = BBTreeMap::new();

	for File in MountainFound {
		for (Name, Path) in File {
			let Entry = Found.entry(Name.clone()).or_insert(Channel {
				EmittedFrom:Vec::new(),

				ListenedFromSky:false,

				Name,
			});

			Entry.EmittedFrom.push(Path);
		}
	}

	for File in SkyFound {
		for Name in File {
			let Entry = Found.entry(Name.clone()).or_insert(Channel {
				EmittedFrom:Vec::new(),

				ListenedFromSky:false,

				Name,
			});

			Entry.ListenedFromSky = true;
		}
	}

	Ok(Found.into_values().collect())
}

/// Turn one handler symbol into the wire name the router matches.
fn Wire(Function:&str) -> String {
	let Stripped =
		M!(Take_Some_Or(Function.strip_prefix("handle_"), Rest, Function));

	let Segments:Vec<&str> = Stripped.split('_').collect();

	let mut Out = String::new();

	for (Index, Segment) in Segments.iter().enumerate() {
		if Index == 0 {
			Out.push_str(Segment);

			continue;
		}

		if Index == 1 {
			Out.push(':');

			Out.push_str(Segment);

			continue;
		}

		let mut Chars = Segment.chars();

		match Chars.next() {
			Some(First) => {
				Out.push(First.to_ascii_uppercase());

				Out.push_str(Chars.as_str());
			},

			None => {},
		}
	}

	Out
}

/// Every file under `Root`, never entering a build or vendor directory.
fn Walk(Root:&Path) -> Vec<PathBuf> {
	crate::Runtime::Walk::Fn(
		Root,
		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => Keep(Name),

				None => true,
			}
		},
		|Entry:&Entry| Entry.File,
	)
	.Paths
}

/// Whether the walk may enter one directory name.
fn Keep(Name:&str) -> bool {
	!matches!(Name, "Target" | "node_modules" | ".git" | "Generated")
}

/// Render the handler registry as tab-indented JSON.
fn RenderRegistry(Found:&[Handler]) -> Type<String> {
	let Document = Catalog {
		Handlers:Found,

		Source:"Element/Maintain/Configuration/Source/Codegen/Sync.rs",

		Total:Found.len(),
	};

	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Document
		.serialize(&mut Writer)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let mut Text = String::from_utf8(Out)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Text.push('\n');

	Ok(Text)
}

/// Render the Sky channel mirror as TypeScript.
fn RenderChannels(Found:&[Channel]) -> Type<String> {
	let mut Out = String::new();

	Out.push_str(concat!(
		"// AUTOGENERATED by Maintain Codegen Sync -- DO NOT EDIT.\n",
		"// Mirror of every `Mountain.emit(\"sky://...\")` call site, ",
		"plus\n",
		"// whether Sky has a listener installed for it.\n\n",
	));

	Out.push_str("export type SkyChannelName =\n");

	match Found.is_empty() {
		true => Out.push_str("\t| string;\n\n"),

		false => {
			for Each in Found {
				Out.push_str(&format!("\t| \"{}\"\n", Each.Name));
			}

			Out.push_str(";\n\n");
		},
	}

	Out.push_str("export const SkyChannels: ReadonlyArray<{\n");

	Out.push_str("\tName: SkyChannelName;\n");

	Out.push_str("\tEmittedFrom: ReadonlyArray<string>;\n");

	Out.push_str("\tListenedFromSky: boolean;\n");

	Out.push_str("}> = ");

	let mut Bytes:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Bytes, Formatter);

	Found
		.serialize(&mut Writer)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let Text = String::from_utf8(Bytes)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Out.push_str(&Text);

	Out.push_str(" as const;\n\n");

	Out.push_str(&format!("export const SkyChannelCount = {};\n", Found.len()));

	Ok(Out)
}

/// Print the channels one side uses without the other.
fn Warn(Found:&[Channel]) {
	let EmitterOnly:Vec<&Channel> = Found
		.iter()
		.filter(|Each| !Each.EmittedFrom.is_empty() && !Each.ListenedFromSky)
		.collect();

	let ListenerOnly:Vec<&Channel> = Found
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty() && Each.ListenedFromSky)
		.collect();

	if !EmitterOnly.is_empty() {
		println!(
			"codegen	warn	{} sky:// channels have emitters but no Sky \
			 listener:",
			EmitterOnly.len()
		);

		for Each in EmitterOnly {
			println!(
				"  - {} (emitted from {} site(s))",
				Each.Name,
				Each.EmittedFrom.len()
			);
		}
	}

	if !ListenerOnly.is_empty() {
		println!(
			concat!(
				"codegen	warn	{} sky:// channels have Sky listeners ",
				"but no Mountain emitter:"
			),
			ListenerOnly.len()
		);

		for Each in ListenerOnly {
			println!("  - {}", Each.Name);
		}
	}
}

/// Compile one scan pattern.
fn Compile(Pattern:&str) -> Type<Regex> {
	Regex::new(Pattern).map_err(|Cause| Enum::Manifest(Cause.to_string()))
}

/// One path relative to the Land root.
fn Relative(LandRoot:&Path, At:&Path) -> String {
	match At.strip_prefix(LandRoot) {
		Ok(Rest) => Rest.display().to_string(),

		Err(_) => At.display().to_string(),
	}
}
