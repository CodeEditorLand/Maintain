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

/// The provenance producer stamped on every file this generator writes.
const Producer:&str = "Maintain Codegen Sync";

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

	let SkyEventText = super::Table::Validate(
		"SkyEvent",

		&super::Table::Render(
			"Element/Common/Configuration/Source/IPC/SkyEvent.rs",

			&SkyEvents,

			"Readonly<Record<string, `sky://${string}`>>",
		),
	)?;

	let ChannelMirrorText = super::Table::Validate(
		"Channel",

		&super::Table::Render(
			"Element/Common/Configuration/Source/IPC/Channel.rs",

			&Channels_,

			"Readonly<Record<string, string>>",
		),
	)?;

	let RouteText = RenderRoute(&RouteAliases, &RoutePredicates)?;

	let DefineText = RenderDefines(&Defines_)?;

	let StubText = RenderStubMap(&Stubs_)?;

	let RegistryAt = LandRoot.join(Registry);

	let ChannelAt = LandRoot.join(Channels);

	let SkyEventAt = LandRoot.join(SkyEventMirror);

	let ChannelMirrorAt = LandRoot.join(ChannelMirror);

	let RouteAt = LandRoot.join(ChannelRouteMirror);

	let DefineAt = LandRoot.join(DefineMirror);

	let StubAt = LandRoot.join(StubMirror);

	let RegistryEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&RegistryAt,

			RegistryText.as_bytes(),

			Producer,
		)?,

		Path:RegistryAt.clone(),
	};

	let ChannelEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&ChannelAt,

			ChannelText.as_bytes(),

			Producer,
		)?,

		Path:ChannelAt.clone(),
	};

	let SkyEventEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&SkyEventAt,

			SkyEventText.as_bytes(),

			Producer,
		)?,

		Path:SkyEventAt.clone(),
	};

	let ChannelMirrorEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&ChannelMirrorAt,

			ChannelMirrorText.as_bytes(),

			Producer,
		)?,

		Path:ChannelMirrorAt.clone(),
	};

	let RouteEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&RouteAt,

			RouteText.as_bytes(),

			Producer,
		)?,

		Path:RouteAt.clone(),
	};

	let DefineEmit = Emit::Struct {
		Changed:super::Table::Differs(
			&DefineAt,

			DefineText.as_bytes(),

			Producer,
		)?,

		Path:DefineAt.clone(),
	};

	let StubEmit = Emit::Struct {
		Changed:super::Table::Differs(&StubAt, StubText.as_bytes(), Producer)?,

		Path:StubAt.clone(),
	};

	match DryRun {
		true => {},

		false => {
			super::Table::Write(&RegistryAt, &RegistryText, Producer)?;

			super::Table::Write(&ChannelAt, &ChannelText, Producer)?;

			super::Table::Write(&SkyEventAt, &SkyEventText, Producer)?;

			super::Table::Write(
				&ChannelMirrorAt,

				&ChannelMirrorText,

				Producer,
			)?;

			super::Table::Write(&RouteAt, &RouteText, Producer)?;

			super::Table::Write(&DefineAt, &DefineText, Producer)?;

			super::Table::Write(&StubAt, &StubText, Producer)?;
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
fn RenderRoute(
	Aliases:&[(String, String)],

	Predicates:&[String],
) -> Type<String> {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(&format!(
		"TS mirror of the `Route` module in {ChannelSource} (single source of \
		 truth; add entries there, never here)."
	)));

	Out.Line(&Hosted::TS::Blank());

	let AliasMembers:Vec<String> = Aliases
		.iter()
		.map(|(Channel, Prefix)| {
			Hosted::TS::Property(Channel, &Hosted::TS::Quote(Prefix))
		})
		.collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"ChannelRouteAlias",

		Some("Readonly<Record<string, string>>"),

		&Hosted::TS::Object_Spaced(&AliasMembers),
	)));

	Out.Line(&Hosted::TS::Blank());

	let PrefixItems:Vec<String> =
		Predicates.iter().map(|Prefix| Hosted::TS::Quote(Prefix)).collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"RoutePredicatePrefixes",

		Some("readonly string[]"),

		&Hosted::TS::Array_Spaced(&PrefixItems),
	)));

	let Rendered = Out.Finish();

	super::Table::Validate("ChannelRouteMap", &Rendered)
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
fn RenderDefines(Rows:&[(String, String, String, String)]) -> Type<String> {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(&format!(
		"TS mirror of `Build::Define::Table` in {DefineSource} (single source \
		 of truth; add entries there, never here)."
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"DefineKind",

		&Hosted::TS::Union(&[
			Hosted::TS::Quote("Dev"),

			Hosted::TS::Quote("Build"),

			Hosted::TS::Quote("Env"),
		]),
	)));

	Out.Line(&Hosted::TS::Blank());

	let RowType = Hosted::TS::TypeLiteral(&[
		Hosted::TS::Field("Define", "string", false),

		Hosted::TS::Field("Env", "string", false),

		Hosted::TS::Field("Default", "string", false),

		Hosted::TS::Field("Kind", "DefineKind", false),
	]);

	let RowItems:Vec<String> = Rows
		.iter()
		.map(|(Define, Env, Default, Kind)| {
			Hosted::TS::InlineObject(&[
				Hosted::TS::Property("Define", &Hosted::TS::Quote(Define)),

				Hosted::TS::Property("Env", &Hosted::TS::Quote(Env)),

				Hosted::TS::Property("Default", &Hosted::TS::Quote(Default)),

				Hosted::TS::Property("Kind", &Hosted::TS::Quote(Kind)),
			])
		})
		.collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"DefineTable",

		Some(&format!("ReadonlyArray<{RowType}>")),

		&Hosted::TS::Array(&RowItems),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Doc(
		"Resolve the define vocabulary to esbuild/Vite `define` values.",
	));

	let DevAssign = Hosted::TS::Assign(
		"Out[Row.Define]",

		"JSON.stringify(\n	Value !== \"production\" || \
		 Env[\"TAURI_ENV_DEBUG\"] === \"true\",\n)",
	);

	let BuildAssign = Hosted::TS::Assign(
		"Out[Row.Define]",

		"JSON.stringify(\n	`${Value === \"production\" ? \"PRODUCTION\" : \
		 \"DEVELOPMENT\"}-${Env[\"Increment\"] ?? \"Unversioned\"}`,\n)",
	);

	let ElseAssign = Hosted::TS::Assign(
		"Out[Row.Define]",

		"JSON.stringify(Value ?? Row.Default)",
	);

	let Branch = Hosted::TS::If(
		"Row.Kind === \"Dev\"",

		&Hosted::TS::Block(&[DevAssign]),

		Some(&Hosted::TS::If(
			"Row.Kind === \"Build\"",

			&Hosted::TS::Block(&[BuildAssign]),

			Some(&Hosted::TS::Block(&[ElseAssign])),
		)),
	);

	let Body = Hosted::TS::Block(&[
		Hosted::TS::Const("Out", Some("Record<string, string>"), "{}"),

		Hosted::TS::Blank(),

		Hosted::TS::ForOf(
			"Row",

			"DefineTable",

			&Hosted::TS::Block(&[
				Hosted::TS::Const("Value", None, "Env[Row.Env]"),

				Hosted::TS::Blank(),

				Branch,
			]),
		),

		Hosted::TS::Blank(),

		Hosted::TS::Return("Out"),
	]);

	let Signature = "function ResolveDefines(\n	Env: Readonly<Record<string, \
	                 string | undefined>>,\n): Record<string, string>";

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Method(Signature, Some(&Body))));

	let Rendered = Out.Finish();

	super::Table::Validate("Defines", &Rendered)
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
fn RenderStubMap(Rows:&[(String, String)]) -> Type<String> {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(&format!(
		"TS mirror of `IPC::ChannelStub::Table` in {StubSource} (single \
		 source of truth; add entries there, never here)."
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"StubRow",

		&Hosted::TS::InlineTypeLiteral(&[
			format!("{};", Hosted::TS::Property("Channel", "string")),

			Hosted::TS::Property("Methods", "Record<string, unknown>"),
		]),
	)));

	Out.Line(&Hosted::TS::Blank());

	let RowItems:Vec<String> = Rows
		.iter()
		.map(|(Channel, Methods)| {
			Hosted::TS::InlineObject(&[
				Hosted::TS::Property("Channel", &Hosted::TS::Quote(Channel)),

				Hosted::TS::Property("Methods", Methods),
			])
		})
		.collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"StubRows",

		Some("ReadonlyArray<StubRow>"),

		&Hosted::TS::Array(&RowItems),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::DocBlock(&[
		"Turn `{\"__Stub\":\"Undefined\"}` / \
		 `{\"__Stub\":\"Resolved\",\"Value\":...}` back "
			.to_string(),

		"into `undefined` and a settled Promise.".to_string(),
	]));

	let StubCheck = |Value:&str| {
		format!(
			"Obj[{}] === {}",

			Hosted::TS::Quote("__Stub"),

			Hosted::TS::Quote(Value)
		)
	};

	let HydrateBody = Hosted::TS::Block(&[
		Hosted::TS::If(
			"Value === null || typeof Value !== \"object\"",

			&Hosted::TS::Return("Value"),

			None,
		),

		Hosted::TS::Blank(),

		Hosted::TS::If(
			"Array.isArray(Value)",

			&Hosted::TS::Return("Value.map(HydrateValue)"),

			None,
		),

		Hosted::TS::Blank(),

		Hosted::TS::Const(
			"Obj",

			Some("Record<string, unknown>"),

			"Value as Record<string, unknown>",
		),

		Hosted::TS::Blank(),

		Hosted::TS::If(
			&StubCheck("Undefined"),

			&Hosted::TS::Return("undefined"),

			None,
		),

		Hosted::TS::Blank(),

		Hosted::TS::If(
			&StubCheck("Resolved"),

			&Hosted::TS::Return(&format!(
				"Promise.resolve(HydrateValue(Obj[{}]))",

				Hosted::TS::Quote("Value")
			)),

			None,
		),

		Hosted::TS::Blank(),

		Hosted::TS::Const("Out", Some("Record<string, unknown>"), "{}"),

		Hosted::TS::Blank(),

		Hosted::TS::ForOf(
			"[Key, Each]",

			"Object.entries(Obj)",

			&Hosted::TS::Assign("Out[Key]", "HydrateValue(Each)"),
		),

		Hosted::TS::Blank(),

		Hosted::TS::Return("Out"),
	]);

	Out.Line(&Hosted::TS::Method(
		"function HydrateValue(Value: unknown): unknown",

		Some(&HydrateBody),
	));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Doc(
		"The hydrated stub table: channel id → method → value.",
	));

	let HydrateStubBody = Hosted::TS::Block(&[
		Hosted::TS::Const(
			"Out",

			Some("Record<string, Record<string, unknown>>"),

			"{}",
		),

		Hosted::TS::Blank(),

		Hosted::TS::ForOf(
			"Row",

			"Rows",

			&Hosted::TS::Block(&[Hosted::TS::Assign(
				"Out[Row.Channel]",

				"HydrateValue(Row.Methods) as Record<string, unknown>",
			)]),
		),

		Hosted::TS::Blank(),

		Hosted::TS::Return("Out"),
	]);

	let HydrateStubSignature = "function HydrateStub(\n	Rows: \
	                            ReadonlyArray<StubRow> = StubRows,\n): \
	                            Record<string, Record<string, unknown>>";

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Method(
		HydrateStubSignature,

		Some(&HydrateStubBody),
	)));

	let Rendered = Out.Finish();

	super::Table::Validate("ChannelStubMap", &Rendered)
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
			if !matches!(
				Eliminate::Language::Of(At),

				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok(Vec::new());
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
			if !matches!(
				Eliminate::Language::Of(At),

				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok(Vec::new());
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

	!crate::Runtime::Walk::Skip::Build(Name)

		&& !crate::Runtime::Walk::Skip::Generated(Name)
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

	let Text = String::from_utf8(Out)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let mut Builder = Hosted::Text::Builder::New();

	Builder.Line(&Text);

	Ok(Builder.Finish())
}

/// Render the Sky channel mirror as TypeScript.
fn RenderChannels(Found:&[Channel]) -> Type<String> {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(
		"Mirror of every `Mountain.emit(\"sky://...\")` call site, plus",
	));

	Out.Line(&Hosted::TS::Comment(
		"whether Sky has a listener installed for it.",
	));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export("type SkyChannelName ="));

	match Found.is_empty() {
		true => {
			Out.Line("	| string;");
		},

		false => {
			for Each in Found {
				Out.Line(&format!("	| {}", Hosted::TS::Quote(&Each.Name)));
			}

			Out.Line(";");
		},
	}

	Out.Line(&Hosted::TS::Blank());

	let RowType = Hosted::TS::TypeLiteral(&[
		Hosted::TS::Field("Name", "SkyChannelName", false),

		Hosted::TS::Field("EmittedFrom", "ReadonlyArray<string>", false),

		Hosted::TS::Field("ListenedFromSky", "boolean", false),
	]);

	let mut Bytes:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"	");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Bytes, Formatter);

	Found
		.serialize(&mut Writer)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let Text = String::from_utf8(Bytes)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SkyChannels",

		Some(&format!("ReadonlyArray<{RowType}>")),

		&format!("{Text} as const"),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SkyChannelCount",

		None,

		&Found.len().to_string(),
	)));

	let Rendered = Out.Finish();

	super::Table::Validate("SkyChannels", &Rendered)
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
