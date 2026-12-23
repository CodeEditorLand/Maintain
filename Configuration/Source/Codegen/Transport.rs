//! # Codegen::Transport: the generated transport manifest tables
//!
//! ## Contract
//!
//! - `RenderRust(Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model`: `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, the `Classified` row struct and `CLASSIFIED` const,
//!   `Entries()` and `Channels()` functions over the
//!   `Common::Transport::Manifest::Entry` types, and `Catalog()`.
//! - `RenderTs(Model) -> Type<String>`: compose the TypeScript manifest
//!   `Element/Wind/Source/Transport/Generated/Manifest.ts` as typed
//!   `Syntactic::TypeScript::Model::Value` objects/arrays and patch the
//!   authored `Transport.ts` skeleton's `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, `ENTRIES`, `CHANNELS` and `CLASSIFIED` declarations
//!   through `Syntactic::TypeScript::Machine::Run` (OXC AST build,
//!   `oxc_codegen` render, round-trip and type-check gate), then validate the
//!   result through `Codegen::Table::Validate`.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `Derive::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, render and validate
//!   both files, and write each only when its bytes differ and `DryRun` is
//!   false; return whether either file changed.
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `Derive::Transport::Fn` reads only the source tables).
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table (mechanism: direct type use).
//! - `MUST NOT` print or splice TypeScript by hand: every generated value is a
//!   typed `Model::Value` rendered by the TypeScript machine (mechanism:
//!   `Machine::Run`).
//! - `MUST NOT` write in a dry run (mechanism: `if DryRun` early return).
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - The Rust entries and channels are functions, not consts, because
//!   `Entry::Transports`, `Channel::Methods` and `Channel::Events` are owned
//!   vectors; only the classified rows are a const table.
//! - Does not switch a runtime dispatcher to the generated rows; the manifest
//!   is a declaration table and the adapters consume it later.
//! - Does not verify that a row's handler executes or that a wire is mounted;
//!   the coverage tests check the source-to-manifest relation.
//!
//! Because: the manifest is a pure projection of `Derive::Transport`, so the
//! build and `Codegen --Check` compare the same bytes.

use std::path::Path;

use Common::Transport::Manifest::Entry::{Channel, Entry, PriorityName, Wire};

use crate::{
	Derive::Transport::Project,
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on the generated manifest files.
const Producer:&str = "Maintain Codegen Transport";

/// The generated Rust manifest module.
const RustTarget:&str =
	"Element/Mountain/Configuration/Generated/Transport/Manifest.rs";

/// The generated TypeScript manifest module.
const TsTarget:&str = "Element/Wind/Source/Transport/Generated/Manifest.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Transport.ts");

/// Compiled `Transport.ts` skeleton (Rest, build time): the authored types and
/// the empty `ENTRIES`/`CHANNELS`/`CLASSIFIED` declarations the TypeScript
/// machine patches.
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Transport.ts");

/// The Rust manifest module documentation.
const Header:&str = r#"//! # Generated::Transport::Manifest: the generated transport manifest rows
//!
//! ## Contract
//!
//! - `Entries()` returns every generated `Common::Transport::Manifest::Entry::Entry`
//!   row, in declaration order: IPC channels, handler-only routes, Sky events,
//!   reverse routes and Water RPC dispatches.
//! - `Channels()` returns every generated `Common::Transport::Manifest::Entry::Channel`
//!   row: IPC prefix channels, the reverse duplex channel and the ExtHostRPC
//!   shape channels.
//! - `CLASSIFIED` lists every source row that is not a manifest row, with its
//!   source and reason.
//! - `ENTRY_COUNT`, `CHANNEL_COUNT` and `CLASSIFIED_COUNT` are the row counts.
//! - `Catalog()` returns the validated `Common::Transport::Manifest::Lookup::Catalog`.
//! - `MUST NOT` be edited by hand: `Maintain Codegen Transport` writes this file.
//!
//! ## Limits
//!
//! - The entries and channels are functions, not consts: `Entry::Transports`,
//!   `Channel::Methods` and `Channel::Events` are owned vectors and cannot be
//!   built in a const initialiser.
//! - A row is a declaration; nothing here dispatches, encodes or selects a
//!   wire at run time.
//!
//! Schema index: this file declares the generated transport manifest tables.
"#;

/// Quote one string as a Rust or TypeScript string literal.
fn Quote(Value:&str) -> String {
	let mut Out = String::with_capacity(Value.len() + 2);

	Out.push('"');

	for Each in Value.chars() {
		match Each {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			_ => Out.push(Each),
		}
	}

	Out.push('"');

	Out
}

/// The `vec![...]` literal of one wire list.
fn RustWires(Wires:&[Wire]) -> String {
	if Wires.is_empty() {
		return String::from("Vec::new()");
	}

	let Parts:Vec<String> = Wires
		.iter()
		.map(|Each| {
			format!(
				"Common::Transport::Manifest::Entry::Wire::{}",
				Each.AsStr()
			)
		})
		.collect();

	format!("vec![{}]", Parts.join(", "))
}

/// The `String::from("...")` list of one name list.
fn RustNames(Names:&[String]) -> String {
	Names
		.iter()
		.map(|Each| format!("String::from({})", Quote(Each)))
		.collect::<Vec<String>>()
		.join(", ")
}

/// Render one entry as a Rust struct literal line.
fn RustEntry(Row:&Entry) -> String {
	let Shape = match Row.Shape.Source {
		Common::Transport::Manifest::Entry::ShapeSource::None => {
			String::from("Common::Transport::Manifest::Entry::ShapeRef::None()")
		},

		Source => {
			format!(
				"Common::Transport::Manifest::Entry::ShapeRef::New({}, {}, \
				 Common::Transport::Manifest::Entry::ShapeSource::{Source:?})",
				Quote(&Row.Shape.Name),
				Quote(&Row.Shape.SchemaId)
			)
		},
	};

	let Proxy = match &Row.Proxy {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::ProxyRef::New({}, \
				 {}))",
				Quote(&Value.ID),
				Quote(&Value.Interface)
			)
		},

		None => String::from("None"),
	};

	let Handler = format!(
		"Common::Transport::Manifest::Entry::HandlerRef::New({}, {}, {})",
		Quote(&Row.Handler.Wire),
		Quote(&Row.Handler.Module),
		Quote(&Row.Handler.Function)
	);

	let Effect = match &Row.EffectClaim {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::EffectClaimRef::New({}, \
				 {}))",
				Quote(&Value.Domain),
				Quote(&Value.Method)
			)
		},

		None => String::from("None"),
	};

	let ChannelId = match &Row.ChannelId {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::ChannelId::New({}))",
				Quote(Value.AsStr())
			)
		},

		None => String::from("None"),
	};

	format!(
		"\t\tCommon::Transport::Manifest::Entry::Entry {{ ID:String::from({}), \
		 Kind:Common::Transport::Manifest::Entry::Kind::{:?}, \
		 Direction:Common::Transport::Manifest::Entry::Direction::{:?}, \
		 Wire:Common::Transport::Manifest::Entry::Wire::{}, Shape:{Shape}, \
		 Proxy:{Proxy}, Handler:{Handler}, EffectClaim:{Effect}, \
		 ChannelId:{ChannelId}, \
		 Cancellation:Common::Transport::Manifest::Entry::Cancellation::None(), \
		 Priority:Common::IPC::Channel::Priority::Enum::{}, \
		 Owner:Common::Transport::Manifest::Entry::Plane::{}, \
		 Transports:{Transports} }}",
		Quote(&Row.ID),
		Row.Kind,
		Row.Direction,
		Row.Wire.AsStr(),
		PriorityName(&Row.Priority),
		Row.Owner.AsStr(),
		Transports = RustWires(&Row.Transports)
	)
}

/// Render one channel as a Rust struct literal line.
fn RustChannel(Row:&Channel) -> String {
	let Proxy = match &Row.Proxy {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::ProxyRef::New({}, \
				 {}))",
				Quote(&Value.ID),
				Quote(&Value.Interface)
			)
		},

		None => String::from("None"),
	};

	let Handler = match &Row.Handler {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::HandlerRef::New({}, \
				 {}, {}))",
				Quote(&Value.Wire),
				Quote(&Value.Module),
				Quote(&Value.Function)
			)
		},

		None => String::from("None"),
	};

	format!(
		"\t\tCommon::Transport::Manifest::Entry::Channel {{ \
		 ID:Common::Transport::Manifest::Entry::ChannelId::New({}), \
		 Wire:Common::Transport::Manifest::Entry::Wire::{}, NumericId:{}, \
		 Kind:Common::Transport::Manifest::Entry::ChannelKind::{:?}, \
		 Methods:vec![{}], Events:vec![{}], Proxy:{Proxy}, Handler:{Handler}, \
		 Cancellation:Common::Transport::Manifest::Entry::Cancellation::None(), \
		 Backpressure:Common::Transport::Manifest::Entry::Backpressure::None(), \
		 Reconnect:Common::Transport::Manifest::Entry::Reconnect::None() }}",
		Quote(Row.ID.AsStr()),
		Row.Wire.AsStr(),
		Row.NumericId,
		Row.Kind,
		RustNames(&Row.Methods),
		RustNames(&Row.Events),
	)
}

/// Render one classified row as a Rust const element line.
fn RustClassified(Row:&Project::Classified) -> String {
	format!(
		"\tClassified {{ Source:{}, ID:{}, Reason:{} }},",
		Quote(&Row.Source),
		Quote(&Row.ID),
		Quote(&Row.Reason)
	)
}

/// The typed object of one shape reference.
fn TsShape(Row:&Entry) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("Name"), Value::String(Row.Shape.Name.clone())),
		(String::from("SchemaId"), Value::String(Row.Shape.SchemaId.clone())),
		(
			String::from("Source"),
			Value::String(format!("{:?}", Row.Shape.Source)),
		),
	])
}

/// The typed object of one proxy reference.
fn TsProxy(
	Row:&Common::Transport::Manifest::Entry::ProxyRef,
) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("ID"), Value::String(Row.ID.clone())),
		(String::from("Interface"), Value::String(Row.Interface.clone())),
	])
}

/// The typed object of one handler reference.
fn TsHandler(
	Row:&Common::Transport::Manifest::Entry::HandlerRef,
) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("Wire"), Value::String(Row.Wire.clone())),
		(String::from("Module"), Value::String(Row.Module.clone())),
		(String::from("Function"), Value::String(Row.Function.clone())),
	])
}

/// The typed object of one cancellation policy.
fn TsCancellation() -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("Supported"), Value::Bool(false)),
		(String::from("Method"), Value::String(String::new())),
	])
}

/// The typed string array of one name list.
fn TsNames(Names:&[String]) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Array(Names.iter().map(|Each| Value::String(Each.clone())).collect())
}

/// The typed object of one entry row.
fn TsEntry(Row:&Entry) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	let mut Members:Vec<(String, Value)> = vec![
		(String::from("ID"), Value::String(Row.ID.clone())),
		(String::from("Kind"), Value::String(format!("{:?}", Row.Kind))),
		(
			String::from("Direction"),
			Value::String(format!("{:?}", Row.Direction)),
		),
		(String::from("Wire"), Value::String(Row.Wire.AsStr().to_string())),
		(String::from("Shape"), TsShape(Row)),
	];

	if let Some(Proxy) = &Row.Proxy {
		Members.push((String::from("Proxy"), TsProxy(Proxy)));
	}

	Members.push((String::from("Handler"), TsHandler(&Row.Handler)));

	if let Some(Claim) = &Row.EffectClaim {
		Members.push((
			String::from("EffectClaim"),
			Value::Object(vec![
				(String::from("Domain"), Value::String(Claim.Domain.clone())),
				(String::from("Method"), Value::String(Claim.Method.clone())),
			]),
		));
	}

	if let Some(ChannelId) = &Row.ChannelId {
		Members.push((
			String::from("ChannelId"),
			Value::String(ChannelId.AsStr().to_string()),
		));
	}

	Members.push((String::from("Cancellation"), TsCancellation()));

	Members.push((
		String::from("Priority"),
		Value::String(PriorityName(&Row.Priority).to_string()),
	));

	Members.push((
		String::from("Owner"),
		Value::String(Row.Owner.AsStr().to_string()),
	));

	if !Row.Transports.is_empty() {
		Members.push((
			String::from("Transports"),
			Value::Array(
				Row.Transports
					.iter()
					.map(|Each| Value::String(Each.AsStr().to_string()))
					.collect(),
			),
		));
	}

	Value::Object(Members)
}

/// The typed object of one channel row.
fn TsChannel(Row:&Channel) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	let mut Members:Vec<(String, Value)> = vec![
		(String::from("ID"), Value::String(Row.ID.AsStr().to_string())),
		(String::from("Wire"), Value::String(Row.Wire.AsStr().to_string())),
		(String::from("NumericId"), Value::Number(f64::from(Row.NumericId))),
		(String::from("Kind"), Value::String(format!("{:?}", Row.Kind))),
	];

	if !Row.Methods.is_empty() {
		Members.push((String::from("Methods"), TsNames(&Row.Methods)));
	}

	if !Row.Events.is_empty() {
		Members.push((String::from("Events"), TsNames(&Row.Events)));
	}

	if let Some(Proxy) = &Row.Proxy {
		Members.push((String::from("Proxy"), TsProxy(Proxy)));
	}

	if let Some(Handler) = &Row.Handler {
		Members.push((String::from("Handler"), TsHandler(Handler)));
	}

	Members.push((String::from("Cancellation"), TsCancellation()));

	Members.push((
		String::from("Backpressure"),
		Value::Object(vec![
			(String::from("Mode"), Value::String(String::from("None"))),
			(String::from("Capacity"), Value::Number(0.0)),
		]),
	));

	Members.push((
		String::from("Reconnect"),
		Value::Object(vec![
			(String::from("Enabled"), Value::Bool(false)),
			(String::from("MaxAttempts"), Value::Number(0.0)),
			(String::from("DelayMilliseconds"), Value::Number(0.0)),
		]),
	));

	Value::Object(Members)
}

/// The typed object of one classified row.
fn TsClassified(
	Row:&Project::Classified,
) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("Source"), Value::String(Row.Source.clone())),
		(String::from("ID"), Value::String(Row.ID.clone())),
		(String::from("Reason"), Value::String(Row.Reason.clone())),
	])
}

/// Render the generated Rust manifest module.
pub fn RenderRust(Model:&Project::Model) -> String {
	let mut Out = String::from(Header);

	Out.push_str("\n/// The number of generated manifest entries.\n");

	Out.push_str(&format!(
		"pub const ENTRY_COUNT:usize = {}usize;\n\n",
		Model.Entries.len()
	));

	Out.push_str("/// The number of generated manifest channels.\n");

	Out.push_str(&format!(
		"pub const CHANNEL_COUNT:usize = {}usize;\n\n",
		Model.Channels.len()
	));

	Out.push_str("/// The number of classified source rows.\n");

	Out.push_str(&format!(
		"pub const CLASSIFIED_COUNT:usize = {}usize;\n\n",
		Model.Classified.len()
	));

	Out.push_str(
		"/// One classified source row that is not a manifest row.\n\
		 #[derive(Clone, Copy, Debug)]\n\
		 pub struct Classified {\n\
		 \t/// The source table (`EffectClaim`, `WaterRPC`, `WaterRoute`, ...).\n\
		 \tpub Source:&'static str,\n\
		 \t/// The source row identifier.\n\
		 \tpub ID:&'static str,\n\
		 \t/// Why the row is not a manifest row.\n\
		 \tpub Reason:&'static str,\n\
		 }\n\n\
		 /// Every classified source row, sorted by source then id.\n\
		 pub const CLASSIFIED:&[Classified] = &[\n",
	);

	for Row in &Model.Classified {
		Out.push_str(&RustClassified(Row));

		Out.push('\n');
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every generated manifest entry, in declaration order.\n\
		 pub fn Entries() -> Vec<Common::Transport::Manifest::Entry::Entry> {\n\
		 \tvec![\n",
	);

	for Row in &Model.Entries {
		Out.push_str(&RustEntry(Row));

		Out.push('\n');
	}

	Out.push_str("\t]\n}\n\n");

	Out.push_str(
		"/// Every generated manifest channel, in declaration order.\n\
		 pub fn Channels() -> Vec<Common::Transport::Manifest::Entry::Channel> {\n\
		 \tvec![\n",
	);

	for Row in &Model.Channels {
		Out.push_str(&RustChannel(Row));

		Out.push('\n');
	}

	Out.push_str("\t]\n}\n\n");

	Out.push_str(
		"/// The validated manifest catalog.\n\
		 ///\n\
		 /// # Errors\n\
		 ///\n\
		 /// Returns the validation refusal when a row or reference is malformed.\n\
		 pub fn Catalog() -> Result<Common::Transport::Manifest::Lookup::Catalog, String> {\n\
		 \tCommon::Transport::Manifest::Lookup::Catalog::New(Entries(), Channels())\n\
		 }\n",
	);

	Out
}

/// Render the generated TypeScript manifest module through the TypeScript
/// machine.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the skeleton does not parse, a patch
/// collides, a declaration has no initialiser, the rendered TypeScript does
/// not round-trip or the type-check gate refuses it.
pub fn RenderTs(Model:&Project::Model) -> Type<String> {
	use Syntactic::TypeScript::Model::Value;

	let Entries:Vec<Value> = Model.Entries.iter().map(TsEntry).collect();

	let Channels:Vec<Value> = Model.Channels.iter().map(TsChannel).collect();

	let Classified:Vec<Value> =
		Model.Classified.iter().map(TsClassified).collect();

	let Patches:Vec<(String, Value)> = vec![
		(
			String::from("ENTRY_COUNT"),
			Value::Number(Model.Entries.len() as f64),
		),
		(
			String::from("CHANNEL_COUNT"),
			Value::Number(Model.Channels.len() as f64),
		),
		(
			String::from("CLASSIFIED_COUNT"),
			Value::Number(Model.Classified.len() as f64),
		),
		(String::from("ENTRIES"), Value::Array(Entries)),
		(String::from("CHANNELS"), Value::Array(Channels)),
		(String::from("CLASSIFIED"), Value::Array(Classified)),
	];

	let Rendered = Syntactic::TypeScript::Machine::Run(Template, &Patches)
		.map_err(Enum::Manifest)?;

	super::Table::Validate("TransportManifest", &Rendered)
}

/// Emit the generated Rust and TypeScript transport manifests.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, validated or
/// rendered, and `Enum::IO` when a target cannot be read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Model = crate::Derive::Transport::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,
		&Model.Channels,
	)
	.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	let Rust = RenderRust(&Model);

	syn::parse_file(&Rust).map_err(|Why| {
		Enum::Manifest(format!(
			"transport: generated Rust does not parse: {Why}"
		))
	})?;

	let Ts = RenderTs(&Model)?;

	let RustPath = LandRoot.join(RustTarget);

	let TsPath = LandRoot.join(TsTarget);

	let RustChanged =
		super::Table::Differs(&RustPath, Rust.as_bytes(), Producer)?;

	let TsChanged = super::Table::Differs(&TsPath, Ts.as_bytes(), Producer)?;

	if DryRun {
		return Ok(RustChanged || TsChanged);
	}

	if RustChanged {
		super::Table::Write(&RustPath, &Rust, Producer)?;
	}

	if TsChanged {
		super::Table::Write(&TsPath, &Ts, Producer)?;
	}

	Ok(RustChanged || TsChanged)
}
