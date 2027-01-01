//! # CodegenSkyBridgeAdapters::SkyBridgeAdapters: emit the typed Sky bridge adapters
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`), the typed ownership and wire rows in
//!   `Store::Derived::Kind::Enum::MainThreadProtocol`
//!   (`Target/Knowledge.redb`), and the authored
//!   `Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json`;
//!   render the typed Sky bridge adapter projection as split TypeScript modules
//!   with per-family registration tables, DTO decoders, a typed handle map, and
//!   owner/origin guards; write the compatibility barrel
//!   `Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts` plus
//!   `SkyBridgeAdapters/Shared.ts`, `SkyBridgeAdapters/MethodRows.ts` and one
//!   `SkyBridgeAdapters/<Family>.ts` module per policy family through
//!   `Generator::Codegen::Engine::Emit::Write` only when bytes differ and
//!   `DryRun` is false; the shared write stage gates each changed `.ts` output
//!   once at its real Sky path so relative imports resolve. Shared is emitted
//!   first so later modules can resolve `./Shared.js` on a clean tree.
//! - `MUST` derive every method row (parameters, return type, register/event
//!   flags, wire name, owner, explicit `RawRelay`/`MountainForward`/`Guard`/
//!   `Origin`) from the Rest facts plus the generated MainThreadProtocol rows,
//!   never from hand-authored method lists (mechanism: `Methods_For_Shape`
//!   joins facts with `ProtocolRows`).
//! - `MUST` refuse a policy family whose shape is absent from facts, a method
//!   without an explicit owner/wire/RawRelay/MountainForward/Guard/Origin row,
//!   a provider row naming an upstream register method that does not exist, or
//!   an unknown decoder type (mechanism: collected `Errors` return
//!   `Enum::Manifest` before rendering).
//! - `MUST` derive `StockOwnsExtHost` from `RawRelay && !MountainForward` and
//!   the native guard from the explicit `Guard`/`Origin` rows, never from an
//!   `Owner` heuristic (mechanism: `Render_Family`).
//! - Every split module probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Begin` with the canonical facts/policy/protocol-row material,
//!   renderer identity and producer before rendering; when every module hits
//!   whose existing output still has its recorded SHA-256 the render is skipped
//!   entirely, and a miss renders only the missed modules (family modules in
//!   parallel on the bounded ordered pool), writes each missed module through
//!   the one write stage in declaration order and records the pre-render marker
//!   on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives
//!   `DryRun`).
//! - No JSON artifact is emitted: the policy is an authored input overlay and
//!   the typed TypeScript projections are the consumer surface. The barrel
//!   re-exports every split module so existing consumers keep their imports;
//!   family-specific consumers import the family module directly to avoid
//!   evaluating the other families and the method-row table.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered TypeScript itself; the shared write
//!   stage gates each changed `.ts` output once at its real path.
//! - Does not publish a new redb row kind; ownership/wire rows stay owned by
//!   `MainThreadProtocol` and are consumed here as typed derived rows.
//! - The policy names DOM relays, registry keys and payload field paths; Sky
//!   channels derive from the generated SurfaceDescriptor SkyEvent rows (the
//!   former policy Channels overlay was retired in task-185); all protocol
//!   method facts come from Rest.

mod Constants {
	pub const Facts: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

	pub const Protocol: &str =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	pub const Policy: &str =
		"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json";

	pub const Directory: &str = "Element/Sky/Source/Generated/Bridge";

	pub const Producer: &str = "Maintain Codegen SkyBridgeAdapters";

	pub const Schema: &str = "Land.SkyBridgeAdapters/1";

	pub const Policy_Schema: &str = "Land.SkyBridgeAdaptersPolicy/1";

	pub const Family_Order: [&str; 14] = [
		"Diagnostics",
		"SCM",
		"LanguageFeatures",
		"Commands",
		"Dialogs",
		"Messages",
		"Decorations",
		"EditorAndOutput",
		"EditorOperations",
		"Debug",
		"Testing",
		"Task",
		"Terminal",
		"WebView",
	];
}

#[derive(Clone)]
struct Parameter_Row {
	Name: String,

	Type: String,

	Optional: bool,

	Rest: bool,
}

#[derive(Clone)]
struct Method_Row {
	Shape: String,

	Method: String,

	Wire: String,

	Owner: String,

	RawRelay: bool,

	MountainForward: bool,

	Guard: Option<(String, String)>,

	Origin: String,

	Provider_Minted: bool,

	Register: bool,

	Event: bool,

	Return_Type: String,

	Parameters: Vec<Parameter_Row>,
}

#[derive(Clone, Debug, Default)]
struct Protocol_Row {
	Owner: Option<String>,

	Wire: Option<String>,

	RawRelay: Option<bool>,

	MountainForward: Option<bool>,

	/// Outer `Some` means the derived row carries an explicit `Guard` column;
	/// inner `None` is an explicit `null` (empty text).
	Guard: Option<Option<(String, String)>>,

	Origin: Option<String>,

	Provider_Minted_By: Option<String>,
}

impl Method_Row {
	fn Registration(&self) -> bool {
		let Bare = self.Method.trim_start_matches('$').to_lowercase();

		self.Register
			|| Bare.starts_with("register")
			|| Bare.starts_with("unregister")
	}
}

/// Emit the generated Sky bridge adapter module.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts, protocol rows or policy cannot be
/// read, parsed or derived, or when the rendered module or write is refused.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"sky bridge adapters: facts not read: {Why}"
			))
		})?;

	let PolicyText = std::fs::read_to_string(LandRoot.join(Constants::Policy))
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"sky bridge adapters: policy not read: {Why}"
			))
		})?;

	let Policy: Value = serde_json::from_str(&PolicyText).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"sky bridge adapters: policy invalid JSON: {Why}"
		))
	})?;

	let ProtocolRows = Read_Protocol_Rows(&Store_Path).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!("sky bridge adapters: {Why}"))
	})?;

	let Facts_Text = serde_json::to_string(&Facts).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"sky bridge adapters: facts invalid: {Why}"
		))
	})?;

	let Protocol_Debug = format!("{ProtocolRows:?}");

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&Hosted::Digest::Bytes::Fn(Facts_Text.as_bytes()),
			&Hosted::Digest::Bytes::Fn(PolicyText.as_bytes()),
			&Protocol_Debug,
		]);

	let Directory = LandRoot.join(Constants::Directory);

	let mut Relatives: Vec<String> = vec![
		String::from("SkyBridgeAdapters/Shared.ts"),
		String::from("SkyBridgeAdapters/MethodRows.ts"),
	];

	for Family in Constants::Family_Order {
		Relatives.push(format!("SkyBridgeAdapters/{Family}.ts"));
	}

	Relatives.push(String::from("SkyBridgeAdapters.ts"));

	let Decisions: Vec<::Generator::Codegen::Engine::Emit::Skip::Decision> =
		Relatives
			.iter()
			.map(|Relative| {
				::Generator::Codegen::Engine::Emit::Skip::Begin(
					LandRoot,
					&Directory.join(Relative),
					Constants::Producer,
					"Codegen::Generator::SkyBridgeAdapters::Render/1",
					&Material,
				)
			})
			.collect();

	let Wanted: BBTreeSet<String> = Relatives
		.iter()
		.zip(Decisions.iter())
		.filter_map(|(Relative, Decision)| {
			matches!(
				Decision,
				::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(_)
			)
			.then(|| Relative.clone())
		})
		.collect();

	let Modules = match Wanted.is_empty() {
		true => Vec::new(),

		false => {
			Render(&Facts, &Policy, &ProtocolRows, &Wanted)
				.map_err(RuntimeErrorEnum::Manifest)?
		},
	};

	let Rendered: BBTreeMap<String, String> = Modules.into_iter().collect();

	let mut Changed = false;

	// Shared runtime first, then the method-row module, the family modules and
	// the compatibility barrel. The order lets each later module's relative
	// import resolve against the modules already emitted on disk.
	for (Relative, Decision) in Relatives.iter().zip(Decisions) {
		match Decision {
			::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {},

			::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(
				Ticket,
			) => {
				let Text = Rendered.get(Relative).ok_or_else(|| {
					RuntimeErrorEnum::Manifest(format!(
						"sky bridge adapters: rendered module {Relative} missing"
					))
				})?;

				let Emitted =
					::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
						&Directory.join(Relative),
						Text.clone().into_bytes(),
						Constants::Producer,
						DryRun,
						None,
					)?;

				Ticket.Record(DryRun);

				Changed |= Emitted.Changed;
			},
		}
	}

	Ok(Changed)
}

fn Str(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn Quote(Value: &str) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| "\"\"".to_string())
}

fn Bool(Value: &Value, Key: &str) -> bool {
	Value.get(Key).and_then(Value::as_bool).unwrap_or(false)
}

/// Read the explicit `Owner`, `Wire`, `RawRelay`, `MountainForward`, `Guard`,
/// `Origin` and provider-minted metadata from the typed
/// `Store::Derived::Kind::Enum::MainThreadProtocol` rows.
fn Read_Protocol_Rows(
	Store_Path: &Path,
) -> Result<BBTreeMap<String, Protocol_Row>, String> {
	let Derived = Store::Derived::Read::Fn(
		Store_Path,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
	)
	.map_err(|Why| {
		format!("MainThreadProtocol derived rows not read: {Why}")
	})?;

	if Derived.is_empty() {
		return Err(
			"no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first"
				.to_string(),
		);
	}

	let mut Rows: BBTreeMap<String, Protocol_Row> = BBTreeMap::new();

	for Each in &Derived {
		let Guard = match Row_Text(Each, "Guard") {
			Some(Text) if Text.is_empty() => Some(None),

			Some(Text) => {
				let (Condition, YieldTo) = Text
					.split_once('|')
					.map(|(Condition, YieldTo)| {
						(Condition.to_string(), YieldTo.to_string())
					})
					.unwrap_or_else(|| (Text.clone(), String::new()));

				Some(Some((Condition, YieldTo)))
			},

			None => None,
		};

		let Provider_Minted_By =
			Row_Text(Each, "ProviderIDOwner").and_then(|Text| {
				if Text.is_empty() {
					None
				} else {
					Text.split('|').nth(1).map(str::to_string)
				}
			});

		Rows.insert(
			Each.Key.clone(),
			Protocol_Row {
				Owner: Row_Text(Each, "Owner"),
				Wire: Row_Text(Each, "Wire"),
				RawRelay: Row_Flag(Each, "RawRelay"),
				MountainForward: Row_Flag(Each, "MountainForward"),
				Guard,
				Origin: Row_Text(Each, "Origin"),
				Provider_Minted_By,
			},
		);
	}

	Ok(Rows)
}

fn Row_Text(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Option<String> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::DerivedValueEnum::Text(Value) => {
				Some(Value.clone())
			},

			_ => None,
		}
	})
}

fn Row_Flag(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Option<bool> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::DerivedValueEnum::Flag(Value) => {
				Some(*Value)
			},

			_ => None,
		}
	})
}

fn Provider_Minted(Row: &Protocol_Row) -> bool {
	Row.Provider_Minted_By.as_deref() == Some("Stock")
		&& Row.Origin.as_deref() == Some("ExtHost")
}

fn Parameters(
	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,
) -> Vec<Parameter_Row> {
	Fact.Params
		.iter()
		.map(|Parameter| {
			Parameter_Row {
				Name: Parameter.Name.clone(),

				Type: Parameter.Type.clone(),

				Optional: Parameter.Optional,

				Rest: Parameter.Rest,
			}
		})
		.collect()
}

fn Methods_For_Shape(
	Shape: &str,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	ProtocolRows: &BBTreeMap<String, Protocol_Row>,

	Errors: &mut Vec<String>,
) -> Vec<Method_Row> {
	if !Facts.Shapes.iter().any(|Each| Each.Name == Shape) {
		Errors.push(format!(
			"policy shape {Shape} is not declared in Rest protocol facts"
		));

		return Vec::new();
	}

	let mut Rows = Vec::new();

	for Fact in Facts.Shape_Methods(Shape) {
		let Key = format!("{Shape}/{}", Fact.Method);

		let Some(Protocol_Row) = ProtocolRows.get(&Key) else {
			Errors.push(format!(
				"MainThreadProtocol rows are missing {Key}; run Maintain Codegen MainThreadProtocol first"
			));

			continue;
		};

		let (
			Some(Owner),
			Some(Wire),
			Some(RawRelay),
			Some(MountainForward),
			Some(Guard),
			Some(Origin),
		) = (
			Protocol_Row.Owner.clone(),
			Protocol_Row.Wire.clone(),
			Protocol_Row.RawRelay,
			Protocol_Row.MountainForward,
			Protocol_Row.Guard.clone(),
			Protocol_Row.Origin.clone(),
		)
		else {
			Errors.push(format!(
				"MainThreadProtocol row {Key} lacks explicit RawRelay/MountainForward/Guard/Origin; run Maintain Codegen MainThreadProtocol first"
			));

			continue;
		};

		if Owner.is_empty() || Wire.is_empty() {
			Errors.push(format!(
				"MainThreadProtocol row {Key} has an empty Owner or Wire"
			));

			continue;
		}

		Rows.push(Method_Row {
			Shape: Shape.to_string(),

			Method: Fact.Method.clone(),

			Wire,

			Owner,

			RawRelay,

			MountainForward,

			Guard,

			Origin,

			Provider_Minted: Provider_Minted(Protocol_Row),

			Register: Fact.Register,

			Event: Fact.Event,

			Return_Type: Fact.Return.clone(),

			Parameters: Parameters(Fact),
		});
	}

	Rows
}

fn Uniform_Owner(Rows: &[Method_Row]) -> Option<String> {
	let First = Rows.first()?.Owner.clone();

	Rows.iter().all(|Row| Row.Owner == First).then_some(First)
}

/// Intern one string in the shared generated pool, returning its index.
fn Intern(
	Pool: &mut Vec<String>,

	Index: &mut BBTreeMap<String, usize>,

	Text: &str,
) -> usize {
	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

fn Render_Channel(Row: &Value, Indent: &str) -> String {
	let mut Fields = vec![
		format!("{Indent}\tKey: {}", Quote(&Str(Row, "Key"))),
		format!("{Indent}\tChannel: {}", Quote(&Str(Row, "Channel"))),
	];

	for Optional in ["SkyEvent", "Relay"] {
		let Value = Str(Row, Optional);

		if !Value.is_empty() {
			Fields.push(format!("{Indent}\t{Optional}: {}", Quote(&Value)));
		}
	}

	Fields.push(format!("{Indent}\tRoundTrip: {}", Bool(Row, "RoundTrip")));

	format!("{Indent}{{\n{}\n{Indent}}}", Fields.join(",\n"))
}

fn Access(Path: &Value) -> Option<String> {
	let Steps = Path.as_array()?;

	if Steps.is_empty() {
		return None;
	}

	let mut Out = String::from("Source");

	for Step in Steps {
		let Name = Step.as_str()?;

		if Name.is_empty()
			|| !Name
				.chars()
				.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		{
			return None;
		}

		let _ = write!(Out, "?.{Name}");
	}

	Some(Out)
}

fn Predicate(Type_Kind: &str, Expression: &str) -> String {
	match Type_Kind {
		"string" => format!("typeof {Expression} === \"string\""),

		"number" => {
			format!(
				"typeof {Expression} === \"number\" && Number.isFinite({Expression})"
			)
		},

		"boolean" => format!("typeof {Expression} === \"boolean\""),

		"array" => format!("Array.isArray({Expression})"),

		"number|null" => {
			format!(
				"(typeof {Expression} === \"number\" && Number.isFinite({Expression})) || {Expression} === null"
			)
		},

		"string|null" => {
			format!(
				"typeof {Expression} === \"string\" || {Expression} === null"
			)
		},

		_ => "false".to_string(),
	}
}

fn Annotation(Type_Kind: &str) -> &'static str {
	match Type_Kind {
		"string" => "string | undefined",

		"number" => "number | undefined",

		"boolean" => "boolean | undefined",

		"array" => "readonly unknown[]",

		"number|null" => "number | null | undefined",

		"string|null" => "string | null | undefined",

		_ => "unknown",
	}
}

fn Render_Decoder(
	Family: &str,

	Payload: &Value,

	Errors: &mut Vec<String>,
) -> String {
	let Name = Str(Payload, "Name");

	let Decoder = Str(Payload, "Decoder");

	let Interface = format!("Sky{Family}{Name}");

	let Function = format!("DecodeSky{Family}{Name}");

	let Fields = Payload
		.get("Fields")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Interface_Lines = Vec::new();

	let mut Body_Lines = Vec::new();

	let mut Return_Fields = Vec::new();

	for Field in &Fields {
		let Field_Name = Str(Field, "Name");

		let Type_Kind = Str(Field, "Type");

		let Fallback = Str(Field, "Fallback");

		if !matches!(
			Type_Kind.as_str(),
			"string"
				| "number"
				| "boolean"
				| "array"
				| "number|null"
				| "string|null"
		) {
			Errors.push(format!(
				"Payloads.{Family}.{Name}.{Field_Name}: unknown decoder type {Type_Kind}"
			));

			continue;
		}

		let Paths = Field
			.get("Paths")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut Expression = if Fallback.is_empty() {
			"undefined".to_string()
		} else {
			Fallback.clone()
		};

		for Path in Paths.iter().rev() {
			let Some(Read) = Access(Path) else {
				Errors.push(format!(
					"Payloads.{Family}.{Name}.{Field_Name}: invalid field path"
				));

				continue;
			};

			Expression = format!(
				"{} ? {Read} : {Expression}",
				Predicate(&Type_Kind, &Read)
			);
		}

		Interface_Lines.push(format!(
			"\treadonly {Field_Name}: {};",
			Annotation(&Type_Kind)
		));

		Body_Lines.push(format!(
			"\tconst {Field_Name}: {} = {Expression};",
			Annotation(&Type_Kind)
		));

		Return_Fields.push(Field_Name);
	}

	format!(
		"export interface {Interface} {{\n{}\n}}\n\n\
export const {Function} = (Payload: unknown): {Interface} => {{\n\
\tconst Source: any = Payload !== null && typeof Payload === \"object\" ? Payload : {{}};\n\
{}\n\
\treturn {{ {} }};\n\
}};\n\n\
export const {Decoder} = {Function};",
		Interface_Lines.join("\n"),
		Body_Lines.join("\n"),
		Return_Fields.join(", "),
	)
}

fn Render_Family(
	Family: &str,

	Family_Policy: &Value,

	Rows: &[Method_Row],

	Errors: &mut Vec<String>,
) -> String {
	let Shape = Str(Family_Policy, "Shape");

	let Shapes: Vec<String> = Family_Policy
		.get("Shapes")
		.and_then(Value::as_array)
		.map(|Each| {
			Each.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	let Shapes = if Shapes.is_empty() {
		if Shape.is_empty() { Vec::new() } else { vec![Shape.clone()] }
	} else {
		Shapes
	};

	let Uniform = Uniform_Owner(Rows);

	let Stock_Owns =
		Rows.iter().all(|Row| Row.RawRelay && !Row.MountainForward);

	let Native_Yield_To_Stock = !Rows.is_empty()
		&& Rows.iter().all(|Row| {
			matches!(
				&Row.Guard,

				Some((Condition, YieldTo))
					if Condition.as_str() == "NativeExtensionHostRPC"
						&& YieldTo.as_str() == "Stock"
			) && Row.Origin == "ExtHost"
		});

	// Descriptor-derived effect/origin policy: one typed row per family from
	// the same generated method rows (Origin + Guard) that drive the guard
	// helpers. Unstamped legacy frames are compatible with Mountain-origin
	// relays (`LegacyCompatibleOrigin` = MountainNative, never yield to stock),
	// so old relay frames still execute in Sky without shape sniffing.
	let Origin_Label = match Rows.first() {
		Some(First) if Rows.iter().all(|Row| Row.Origin == First.Origin) => {
			First.Origin.clone()
		},

		_ => String::from("Any"),
	};

	let Uniform_Guard = match Rows.first().and_then(|Row| Row.Guard.clone()) {
		Some(First)
			if Rows.iter().all(|Row| Row.Guard.as_ref() == Some(&First)) =>
		{
			Some(First)
		},

		_ => None,
	};

	let Guard_Json = match &Uniform_Guard {
		Some((Condition, YieldTo)) => {
			format!(
				"{{ \"Condition\": {}, \"YieldTo\": {} }}",
				Quote(Condition),
				Quote(YieldTo),
			)
		},

		None => String::from("null"),
	};

	let mut Out = String::new();

	// --- payload DTO decoders ---------------------------------------------
	let Payloads = Family_Policy
		.get("Payloads")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Decoder_Properties = Vec::new();

	for Payload in &Payloads {
		let Name = Str(Payload, "Name");

		Out.push_str(&Render_Decoder(Family, Payload, Errors));

		Out.push_str("\n\n");

		Decoder_Properties
			.push(format!("\tDecode{Name}: DecodeSky{Family}{Name}"));
	}

	// --- channels ---------------------------------------------------------
	let Channels = Family_Policy
		.get("Channels")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Channel_Lines: Vec<String> =
		Channels.iter().map(|Row| Render_Channel(Row, "\t")).collect();

	let _ = write!(
		Out,
		"export const Sky{Family}Channels: readonly SkyBridgeChannelRow[] = [\n{}\n];\n\n",
		Channel_Lines.join(",\n"),
	);

	// --- owner/origin guard ----------------------------------------------
	let _ = write!(
		Out,
		"export const Sky{Family}NativeYieldToStock: boolean = {Native_Yield_To_Stock};\n\n\
export const Sky{Family}ShouldProject = (Owner: string, NativeExtensionHostOwns: boolean): boolean => {{\n\
\tif (NativeExtensionHostOwns && Sky{Family}NativeYieldToStock) {{\n\
\t\treturn SkyBridgeProviderMintedOwnerPrefix !== null && Owner.startsWith(SkyBridgeProviderMintedOwnerPrefix);\n\
\t}}\n\
\n\
\treturn true;\n\
}};\n\n"
	);

	let _ = write!(
		Out,
		"export const Sky{Family}StockOwnsExtHost: boolean = {Stock_Owns};\n\n\
export const Sky{Family}NativeExtensionHostOwns = (): boolean => Sky{Family}StockOwnsExtHost && IsNativeExtensionHostRPC();\n\n"
	);

	let _ = write!(
		Out,
		"export const Sky{Family}EffectPolicy: SkyBridgeEffectPolicyRow = {{\n\tFamily: {},\n\tGuard: {},\n\tOrigin: {},\n\tYieldToStock: {},\n\tLegacyCompatibleOrigin: \"MountainNative\",\n\tLegacyYieldsToStock: false\n}};\n\n",
		Quote(Family),
		Guard_Json,
		Quote(&Origin_Label),
		Native_Yield_To_Stock,
	);

	// --- language-feature provider registration rows ---------------------
	if Family == "LanguageFeatures" {
		let Providers = Family_Policy
			.get("Providers")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut Pool: Vec<String> = vec![String::new()];

		let mut Pool_Index: BBTreeMap<String, usize> = BBTreeMap::new();

		Pool_Index.insert(String::new(), 0);

		let mut Row_Values: Vec<String> = Vec::new();

		let mut Keys = Vec::new();

		for Provider in &Providers {
			let Registry_Key = Str(Provider, "RegistryKey");

			let Provide = Str(Provider, "Provide");

			let Upstream = Str(Provider, "UpstreamRegister");

			let Some(Row) = Rows.iter().find(|Row| Row.Method == Upstream)
			else {
				Errors.push(format!(
					"Providers.{Registry_Key}: upstream register method {Upstream} is not in MainThreadLanguageFeaturesShape facts"
				));

				continue;
			};

			if Registry_Key.is_empty() || Provide.is_empty() {
				Errors.push(format!(
					"Providers.{Registry_Key}: RegistryKey and Provide must be non-empty"
				));

				continue;
			}

			Keys.push(Quote(&Registry_Key));

			let Registry_Key_Index =
				Intern(&mut Pool, &mut Pool_Index, &Registry_Key);

			let Provide_Index = Intern(&mut Pool, &mut Pool_Index, &Provide);

			let Upstream_Index = Intern(&mut Pool, &mut Pool_Index, &Upstream);

			let Wire_Index = Intern(&mut Pool, &mut Pool_Index, &Row.Wire);

			let Owner_Index = Intern(&mut Pool, &mut Pool_Index, &Row.Owner);

			let Guard = match &Row.Guard {
				Some((Condition, YieldTo)) => {
					format!(
						"[{}, {}]",
						Intern(&mut Pool, &mut Pool_Index, Condition),
						Intern(&mut Pool, &mut Pool_Index, YieldTo),
					)
				},

				None => "null".to_string(),
			};

			let Origin_Index = Intern(&mut Pool, &mut Pool_Index, &Row.Origin);

			let Parameters: Vec<String> = Row
				.Parameters
				.iter()
				.map(|Parameter| {
					format!(
						"[{}, {}, {}, {}]",
						Intern(&mut Pool, &mut Pool_Index, &Parameter.Name),
						Intern(&mut Pool, &mut Pool_Index, &Parameter.Type),
						u8::from(Parameter.Optional),
						u8::from(Parameter.Rest),
					)
				})
				.collect();

			Row_Values.push(format!(
				"\t[{}, {}, {}, {}, {}, {}, {}, {}, {}, [{}]],",
				Registry_Key_Index,
				Provide_Index,
				Upstream_Index,
				Wire_Index,
				Owner_Index,
				u8::from(Row.RawRelay),
				u8::from(Row.MountainForward),
				Guard,
				Origin_Index,
				Parameters.join(", "),
			));
		}

		let Pool_Lines: Vec<String> =
			Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

		let _ = write!(
			Out,
			"export type SkyLanguageFeatureRegistryKey = {};\n\n\
export interface SkyLanguageFeatureProviderRow {{\n\
\treadonly RegistryKey: SkyLanguageFeatureRegistryKey;\n\
\treadonly Provide: string;\n\
\treadonly UpstreamRegister: string;\n\
\treadonly Wire: string;\n\
\treadonly Owner: SkyBridgeOwner;\n\
\treadonly RawRelay: boolean;\n\
\treadonly MountainForward: boolean;\n\
\treadonly Guard: SkyBridgeGuard | null;\n\
\treadonly Origin: SkyBridgeOrigin;\n\
\treadonly Parameters: readonly SkyBridgeParameter[];\n\
}}\n\n\
const SkyLanguageFeatureStrings: readonly string[] = [\n{}\n];\n\n\
type SkyLanguageFeatureProviderRowValues = readonly [\n\
\tRegistryKey: number,\n\
\tProvide: number,\n\
\tUpstreamRegister: number,\n\
\tWire: number,\n\
\tOwner: number,\n\
\tRawRelay: 0 | 1,\n\
\tMountainForward: 0 | 1,\n\
\tGuard: readonly [Condition: number, YieldTo: number] | null,\n\
\tOrigin: number,\n\
\tParameters: readonly (readonly [Name: number, Type: number, Optional: 0 | 1, Rest: 0 | 1])[],\n\
];\n\n\
const SkyLanguageFeatureProviderRowValues: readonly SkyLanguageFeatureProviderRowValues[] = [\n{}\n];\n\n\
const DecodeSkyLanguageFeatureProviderRow = (Values: SkyLanguageFeatureProviderRowValues): SkyLanguageFeatureProviderRow => {{\n\
\tconst [RegistryKey, Provide, UpstreamRegister, Wire, Owner, RawRelay, MountainForward, Guard, Origin, Parameters] = Values;\n\
\n\
\treturn {{\n\
\t\tRegistryKey: SkyLanguageFeatureStrings[RegistryKey]! as SkyLanguageFeatureRegistryKey,\n\
\t\tProvide: SkyLanguageFeatureStrings[Provide]!,\n\
\t\tUpstreamRegister: SkyLanguageFeatureStrings[UpstreamRegister]!,\n\
\t\tWire: SkyLanguageFeatureStrings[Wire]!,\n\
\t\tOwner: SkyLanguageFeatureStrings[Owner]! as SkyBridgeOwner,\n\
\t\tRawRelay: RawRelay === 1,\n\
\t\tMountainForward: MountainForward === 1,\n\
\t\tGuard: Guard === null ? null : {{\n\
\t\t\tCondition: SkyLanguageFeatureStrings[Guard[0]]! as NonNullable<SkyLanguageFeatureProviderRow[\"Guard\"]>[\"Condition\"],\n\
\t\t\tYieldTo: SkyLanguageFeatureStrings[Guard[1]]! as NonNullable<SkyLanguageFeatureProviderRow[\"Guard\"]>[\"YieldTo\"],\n\
\t\t}},\n\
\t\tOrigin: SkyLanguageFeatureStrings[Origin]! as SkyBridgeOrigin,\n\
\t\tParameters: Parameters.map(([Name, Type, Optional, Rest]) => ({{ Name: SkyLanguageFeatureStrings[Name]!, Type: SkyLanguageFeatureStrings[Type]!, Optional: Optional === 1, Rest: Rest === 1 }})),\n\
\t}};\n\
}};\n\n\
export const SkyLanguageFeatureProviderRows: readonly SkyLanguageFeatureProviderRow[] = SkyLanguageFeatureProviderRowValues.map(DecodeSkyLanguageFeatureProviderRow);\n\n",
			Keys.join(" | "),
			Pool_Lines.join("\n"),
			Row_Values.join("\n"),
		);
	}

	// --- family adapter object -------------------------------------------
	let mut Properties = Vec::new();

	if Shapes.len() == 1 {
		Properties.push(format!("\tShape: {}", Quote(&Shapes[0])));
	}

	Properties.push(format!(
		"\tShapes: [{}]",
		Shapes.iter().map(|Each| Quote(Each)).collect::<Vec<_>>().join(", ")
	));

	if let Some(Owner) = &Uniform {
		Properties.push(format!("\tOwner: {}", Quote(Owner)));
	}

	Properties.push(format!("\tStockOwnsExtHost: Sky{Family}StockOwnsExtHost"));

	Properties.push(format!(
		"\tNativeExtensionHostOwns: Sky{Family}NativeExtensionHostOwns"
	));

	Properties
		.push(format!("\tNativeYieldToStock: Sky{Family}NativeYieldToStock"));

	Properties.push(format!("\tEffectPolicy: Sky{Family}EffectPolicy"));

	Properties.push(format!("\tChannels: Sky{Family}Channels"));

	for (Index, Row) in Channels.iter().enumerate() {
		let Key = Str(Row, "Key");

		if Key.is_empty()
			|| !Key
				.chars()
				.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		{
			Errors
				.push(format!("Channels.{Family}: invalid channel Key {Key}"));

			continue;
		}

		Properties.push(format!(
			"\t{Key}Channel: Sky{Family}Channels[{Index}].Channel"
		));
	}

	if Family == "SCM" {
		Properties
			.push(format!("\tNativeProviderOwnsRepository: {Stock_Owns}"));

		Properties
			.push(format!("\tNativeExtensionHostOwnsQuickDiff: {Stock_Owns}"));

		let Handle_Keys: Vec<String> = Family_Policy
			.get("HandleKeys")
			.and_then(Value::as_array)
			.map(|Keys| {
				Keys.iter().filter_map(Value::as_str).map(Quote).collect()
			})
			.unwrap_or_default();

		Properties.push(format!(
			"\tDecodeHandle: (Value: unknown): number | undefined => DecodeBridgeHandle(Value, [{}])",

			Handle_Keys.join(", ")
		));
	}

	if Family == "LanguageFeatures" {
		Properties
			.push("\tProviderRows: SkyLanguageFeatureProviderRows".to_string());

		Properties.push(
			"\tDecodeProviderHandle: DecodeSkyProviderHandle".to_string(),
		);
	}

	Properties.extend(Decoder_Properties);

	Properties.push(format!("\tShouldProject: Sky{Family}ShouldProject"));

	let _ = write!(
		Out,
		"export const Sky{Family}Adapter = {{\n{}\n}} as const;\n\n",
		Properties.join(",\n"),
	);

	Out
}

fn Render(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Policy: &Value,

	ProtocolRows: &BBTreeMap<String, Protocol_Row>,

	Wanted: &BBTreeSet<String>,
) -> Result<Vec<(String, String)>, String> {
	if Policy.get("Schema").and_then(Value::as_str)
		!= Some(Constants::Policy_Schema)
	{
		return Err(format!(
			"policy: expected Schema {}",
			Constants::Policy_Schema
		));
	}

	let Families = Policy
		.get("Families")
		.and_then(Value::as_object)
		.ok_or_else(|| "policy: missing `Families`".to_string())?;

	let mut Errors: Vec<String> = Vec::new();

	let mut Methods: Vec<Method_Row> = Vec::new();

	let mut Seen_Methods: BBTreeSet<String> = BBTreeSet::new();

	let mut Per_Family: BBTreeMap<String, Vec<Method_Row>> = BBTreeMap::new();

	let mut Family_Shapes: Vec<String> = Vec::new();

	for Family in Constants::Family_Order {
		let Some(Family_Policy) = Families.get(Family) else {
			Errors.push(format!("policy: missing family {Family}"));

			continue;
		};

		let mut Shapes_For_Family: Vec<String> = Family_Policy
			.get("Shapes")
			.and_then(Value::as_array)
			.map(|Each| {
				Each.iter()
					.filter_map(Value::as_str)
					.map(str::to_string)
					.collect()
			})
			.unwrap_or_default();

		if Shapes_For_Family.is_empty() {
			let Shape = Str(Family_Policy, "Shape");

			if Shape.is_empty() {
				Errors.push(format!(
					"policy: family {Family} has no Shape or Shapes"
				));

				continue;
			}

			Shapes_For_Family.push(Shape);
		}

		let mut Rows = Vec::new();

		for Shape in &Shapes_For_Family {
			Rows.extend(Methods_For_Shape(
				Shape,
				Facts,
				ProtocolRows,
				&mut Errors,
			));

			if !Family_Shapes.iter().any(|Each| Each == Shape) {
				Family_Shapes.push(Shape.clone());
			}
		}

		for Row in &Rows {
			if Seen_Methods.insert(format!("{}/{}", Row.Shape, Row.Method)) {
				Methods.push(Row.clone());
			}
		}

		Per_Family.insert(Family.to_string(), Rows);
	}

	if !Errors.is_empty() {
		return Err(Errors.join("; "));
	}

	let Provider_Minted_Prefix =
		if Methods.iter().any(|Row| Row.Provider_Minted) {
			"\"$\""
		} else {
			"null"
		};

	let Module_Header = format!(
		"// Run: {}\n// Check: {} --Check\n//\n// Split from the Sky bridge adapter projection; do not edit by hand.\n\n",
		Constants::Producer,
		Constants::Producer,
	);

	let mut Modules: Vec<(String, String)> = Vec::new();

	// --- shared runtime, types and helpers -------------------------------
	if Wanted.contains("SkyBridgeAdapters/Shared.ts") {
		let mut Shared = String::new();

		Shared.push_str(&Module_Header);

		Shared.push_str(
		"export type SkyBridgeOwner = \"StockRenderer\" | \"Mountain\" | \"Split\";\n\n\
export type SkyBridgeOrigin = \"ExtHost\" | \"MountainNative\" | \"Wind\" | \"Test\" | \"Native\" | \"Any\";\n\n\
export interface SkyBridgeGuard {\n\
\treadonly Condition: \"NativeExtensionHostRPC\" | \"OriginExtHost\";\n\
\treadonly YieldTo: \"Stock\" | \"Mountain\";\n\
}\n\n\
export interface SkyBridgeEffectPolicyRow {\n\
\treadonly Family: string;\n\
\treadonly Guard: SkyBridgeGuard | null;\n\
\treadonly Origin: SkyBridgeOrigin;\n\
\treadonly YieldToStock: boolean;\n\
\treadonly LegacyCompatibleOrigin: SkyBridgeOrigin;\n\
\treadonly LegacyYieldsToStock: boolean;\n\
}\n\n\
export interface SkyBridgeParameter {\n\
\treadonly Name: string;\n\
\treadonly Type: string;\n\
\treadonly Optional: boolean;\n\
\treadonly Rest: boolean;\n\
}\n\n\
export interface SkyBridgeMethodRow {\n\
\treadonly Shape: string;\n\
\treadonly Method: string;\n\
\treadonly Wire: string;\n\
\treadonly Owner: SkyBridgeOwner;\n\
\treadonly RawRelay: boolean;\n\
\treadonly MountainForward: boolean;\n\
\treadonly Guard: SkyBridgeGuard | null;\n\
\treadonly Origin: SkyBridgeOrigin;\n\
\treadonly Register: boolean;\n\
\treadonly Event: boolean;\n\
\treadonly Parameters: readonly SkyBridgeParameter[];\n\
\treadonly ReturnType: string;\n\
}\n\n\
export interface SkyBridgeChannelRow {\n\
\treadonly Key: string;\n\
\treadonly Channel: string;\n\
\treadonly SkyEvent?: string;\n\
\treadonly Relay?: string;\n\
\treadonly RoundTrip: boolean;\n\
}\n\n\
export interface SkyBridgeAdaptersProvenanceRecord {\n\
\treadonly Schema: string;\n\
\treadonly Producer: string;\n\
\treadonly FactsPath: string;\n\
\treadonly ProtocolRowsPath: string;\n\
\treadonly PolicyPath: string;\n\
\treadonly MethodCount: number;\n\
\treadonly RegistrationCount: number;\n\
}\n\n",
	);

		let _ = write!(
			Shared,
			"export const SkyBridgeProviderMintedOwnerPrefix: string | null = {Provider_Minted_Prefix};\n\n"
		);

		let _ = write!(
			Shared,
			"export const SkyBridgeAdaptersProvenance: SkyBridgeAdaptersProvenanceRecord = {{\n\
\t\"Schema\": {},\n\
\t\"Producer\": {},\n\
\t\"FactsPath\": {},\n\
\t\"ProtocolRowsPath\": {},\n\
\t\"PolicyPath\": {},\n\
\t\"MethodCount\": {},\n\
\t\"RegistrationCount\": {}\n\
}};\n\n",
			Quote(Constants::Schema),
			Quote(Constants::Producer),
			Quote(Constants::Facts),
			Quote(Constants::Protocol),
			Quote(Constants::Policy),
			Methods.len(),
			Methods.iter().filter(|Row| Row.Registration()).count(),
		);

		Shared.push_str(
		"export class SkyBridgeHandleMap<TKey, TValue> {\n\
\tprivate readonly Entries: Map<TKey, TValue> = new Map<TKey, TValue>();\n\n\
\tpublic get size(): number {\n\
\t\treturn this.Entries.size;\n\
\t}\n\n\
\tpublic has(Key: TKey): boolean {\n\
\t\treturn this.Entries.has(Key);\n\
\t}\n\n\
\tpublic get(Key: TKey): TValue | undefined {\n\
\t\treturn this.Entries.get(Key);\n\
\t}\n\n\
\tpublic set(Key: TKey, Value: TValue): this {\n\
\t\tthis.Entries.set(Key, Value);\n\n\
\t\treturn this;\n\
\t}\n\n\
\tpublic delete(Key: TKey): boolean {\n\
\t\treturn this.Entries.delete(Key);\n\
\t}\n\n\
\tpublic clear(): void {\n\
\t\tthis.Entries.clear();\n\
\t}\n\n\
\tpublic keys(): IterableIterator<TKey> {\n\
\t\treturn this.Entries.keys();\n\
\t}\n\n\
\tpublic values(): IterableIterator<TValue> {\n\
\t\treturn this.Entries.values();\n\
\t}\n\n\
\tpublic entries(): IterableIterator<[TKey, TValue]> {\n\
\t\treturn this.Entries.entries();\n\
\t}\n\
\n\
\tpublic [Symbol.iterator](): IterableIterator<[TKey, TValue]> {\n\
\t\treturn this.Entries.entries();\n\
\t}\n\
}\n\n\
export const DecodeBridgeEnvelope = (RawPayload: unknown): { readonly Body: any; readonly RequestIdentifier: string | undefined } => {\n\
\tif (RawPayload !== null && typeof RawPayload === \"object\" && Object.prototype.hasOwnProperty.call(RawPayload, \"Payload\")) {\n\
\t\tconst Envelope: any = RawPayload;\n\
\t\tconst Inner = Envelope.Payload;\n\n\
\t\tif (Inner === null || typeof Inner === \"object\") {\n\
\t\t\treturn {\n\
\t\t\t\tBody: Inner ?? {},\n\
\t\t\t\tRequestIdentifier: typeof Envelope.RequestIdentifier === \"string\" ? Envelope.RequestIdentifier : undefined,\n\
\t\t\t};\n\
\t\t}\n\
\t}\n\n\
\treturn { Body: RawPayload, RequestIdentifier: undefined };\n\
};\n\n\
export const DecodeBridgeHandle = (Value: unknown, Keys: readonly string[]): number | undefined => {\n\
\tif (Value === null || typeof Value !== \"object\") return undefined;\n\n\
\tconst Source: any = Value;\n\n\
\tfor (const Key of Keys) {\n\
\t\tconst Raw = Source[Key];\n\n\
\t\tif (typeof Raw === \"number\" && Number.isFinite(Raw)) return Raw;\n\
\t}\n\n\
\treturn undefined;\n\
};\n\n\
export const DecodeSkyProviderHandle = (Value: unknown): number | undefined => {\n\
\tif (Value === null || typeof Value !== \"object\") return undefined;\n\n\
\tconst Source: any = Value;\n\
\tconst Raw = Source._providerHandle ?? Source.providerHandle;\n\n\
\tif (typeof Raw === \"number\" && Number.isFinite(Raw)) return Raw;\n\n\
\tif (typeof Raw === \"string\" && /^\\d+$/.test(Raw)) return Number(Raw);\n\n\
\treturn undefined;\n\
};\n\n",
	);

		Modules.push(("SkyBridgeAdapters/Shared.ts".to_string(), Shared));
	}

	// --- method and registration rows ------------------------------------
	// One shared string pool and positional rows decoded at load keep the
	// method table compact; the registration rows are derived from the same
	// decoded rows with the same `Registration` predicate the provenance count
	// uses, so the two tables cannot drift.
	if Wanted.contains("SkyBridgeAdapters/MethodRows.ts") {
		let mut Pool: Vec<String> = vec![String::new()];

		let mut Pool_Index: BBTreeMap<String, usize> = BBTreeMap::new();

		Pool_Index.insert(String::new(), 0);

		let mut Row_Values: Vec<String> = Vec::new();

		for Row in &Methods {
			let Shape = Intern(&mut Pool, &mut Pool_Index, &Row.Shape);

			let Method = Intern(&mut Pool, &mut Pool_Index, &Row.Method);

			let Wire = Intern(&mut Pool, &mut Pool_Index, &Row.Wire);

			let Owner = Intern(&mut Pool, &mut Pool_Index, &Row.Owner);

			let Guard = match &Row.Guard {
				Some((Condition, YieldTo)) => {
					format!(
						"[{}, {}]",
						Intern(&mut Pool, &mut Pool_Index, Condition),
						Intern(&mut Pool, &mut Pool_Index, YieldTo),
					)
				},

				None => "null".to_string(),
			};

			let Origin = Intern(&mut Pool, &mut Pool_Index, &Row.Origin);

			let Parameters: Vec<String> = Row
				.Parameters
				.iter()
				.map(|Parameter| {
					format!(
						"[{}, {}, {}, {}]",
						Intern(&mut Pool, &mut Pool_Index, &Parameter.Name),
						Intern(&mut Pool, &mut Pool_Index, &Parameter.Type),
						u8::from(Parameter.Optional),
						u8::from(Parameter.Rest),
					)
				})
				.collect();

			let Return_Type =
				Intern(&mut Pool, &mut Pool_Index, &Row.Return_Type);

			Row_Values.push(format!(
				"\t[{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, [{}], {}],",
				Shape,
				Method,
				Wire,
				Owner,
				u8::from(Row.RawRelay),
				u8::from(Row.MountainForward),
				Guard,
				Origin,
				u8::from(Row.Register),
				u8::from(Row.Event),
				Parameters.join(", "),
				Return_Type,
			));
		}

		let Pool_Lines: Vec<String> =
			Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

		let mut Rows_Module = String::new();

		Rows_Module.push_str(&Module_Header);

		Rows_Module.push_str(
			"import type { SkyBridgeMethodRow } from \"./Shared.js\";\n\n",
		);

		let _ = write!(
			Rows_Module,
			"const SkyBridgeMethodStrings: readonly string[] = [\n{}\n];\n\n",
			Pool_Lines.join("\n"),
		);

		Rows_Module.push_str(
		"type SkyBridgeMethodRowValues = readonly [\n\
\tShape: number,\n\
\tMethod: number,\n\
\tWire: number,\n\
\tOwner: number,\n\
\tRawRelay: 0 | 1,\n\
\tMountainForward: 0 | 1,\n\
\tGuard: readonly [Condition: number, YieldTo: number] | null,\n\
\tOrigin: number,\n\
\tRegister: 0 | 1,\n\
\tEvent: 0 | 1,\n\
\tParameters: readonly (readonly [Name: number, Type: number, Optional: 0 | 1, Rest: 0 | 1])[],\n\
\tReturnType: number,\n\
];\n\n",
	);

		let _ = write!(
			Rows_Module,
			"const SkyBridgeMethodRowValues: readonly SkyBridgeMethodRowValues[] = [\n{}\n];\n\n",
			Row_Values.join("\n"),
		);

		Rows_Module.push_str(
		"const DecodeSkyBridgeMethodRow = (Values: SkyBridgeMethodRowValues): SkyBridgeMethodRow => {\n\
\tconst [Shape, Method, Wire, Owner, RawRelay, MountainForward, Guard, Origin, Register, Event, Parameters, ReturnType] = Values;\n\
\n\
\treturn {\n\
\t\tShape: SkyBridgeMethodStrings[Shape]!,\n\
\t\tMethod: SkyBridgeMethodStrings[Method]!,\n\
\t\tWire: SkyBridgeMethodStrings[Wire]!,\n\
\t\tOwner: SkyBridgeMethodStrings[Owner]! as SkyBridgeMethodRow[\"Owner\"],\n\
\t\tRawRelay: RawRelay === 1,\n\
\t\tMountainForward: MountainForward === 1,\n\
\t\tGuard: Guard === null ? null : {\n\
\t\t\tCondition: SkyBridgeMethodStrings[Guard[0]]! as NonNullable<SkyBridgeMethodRow[\"Guard\"]>[\"Condition\"],\n\
\t\t\tYieldTo: SkyBridgeMethodStrings[Guard[1]]! as NonNullable<SkyBridgeMethodRow[\"Guard\"]>[\"YieldTo\"],\n\
\t\t},\n\
\t\tOrigin: SkyBridgeMethodStrings[Origin]! as SkyBridgeMethodRow[\"Origin\"],\n\
\t\tRegister: Register === 1,\n\
\t\tEvent: Event === 1,\n\
\t\tParameters: Parameters.map(([Name, Type, Optional, Rest]) => ({ Name: SkyBridgeMethodStrings[Name]!, Type: SkyBridgeMethodStrings[Type]!, Optional: Optional === 1, Rest: Rest === 1 })),\n\
\t\tReturnType: SkyBridgeMethodStrings[ReturnType]!,\n\
\t};\n\
};\n\n",
	);

		Rows_Module.push_str(
		"const SkyBridgeMethodEntries: readonly SkyBridgeMethodRow[] = SkyBridgeMethodRowValues.map(DecodeSkyBridgeMethodRow);\n\n",
	);

		Rows_Module.push_str(
		"export const SkyBridgeMethodRows: Readonly<Record<string, SkyBridgeMethodRow>> = Object.fromEntries(SkyBridgeMethodEntries.map((Row): [string, SkyBridgeMethodRow] => [`${Row.Shape}/${Row.Method}`, Row]));\n\n",
	);

		Rows_Module.push_str(
		"export const SkyBridgeRegistrationRows: readonly SkyBridgeMethodRow[] = SkyBridgeMethodEntries.filter((Row) => {\n\
\tconst Bare = Row.Method.replace(/^\\$+/, \"\").toLowerCase();\n\
\treturn Row.Register || Bare.startsWith(\"register\") || Bare.startsWith(\"unregister\");\n\
});\n\n",
	);

		Modules
			.push(("SkyBridgeAdapters/MethodRows.ts".to_string(), Rows_Module));
	}

	// --- one generated module per family ---------------------------------
	let Tasks: Vec<(&str, &Value, &Vec<Method_Row>)> = Constants::Family_Order
		.iter()
		.filter(|Family| {
			Wanted.contains(&format!("SkyBridgeAdapters/{Family}.ts"))
		})
		.filter_map(|Family| {
			let Family_Policy = Families.get(*Family)?;

			let Rows = Per_Family.get(*Family)?;

			Some((*Family, Family_Policy, Rows))
		})
		.collect();

	let Rendered:Vec<(String, String, Vec<String>)> =
		::Runtime::Pool::Ordered::Each::Fn(
			&Tasks,

			|(Family, Family_Policy, Rows)| -> Result<(String, String, Vec<String>), String> {
				let Family:&str = *Family;

				let Family_Policy:&Value = *Family_Policy;

				let Rows:&[Method_Row] = Rows.as_slice();

				let mut Local_Errors:Vec<String> = Vec::new();

				let mut Family_Module = String::new();

				Family_Module.push_str(&Module_Header);

				Family_Module.push_str(
					"import { IsNativeExtensionHostRPC } from \"../../../Function/Sky/Bridge/NativeExtensionHostRPC.js\";\n\n",
				);

				let mut Shared_Imports = vec![
					"SkyBridgeProviderMintedOwnerPrefix".to_string(),
					"type SkyBridgeChannelRow".to_string(),
					"type SkyBridgeEffectPolicyRow".to_string(),
				];

				if Family == "SCM" {
					Shared_Imports.push("DecodeBridgeHandle".to_string());
				}

				if Family == "LanguageFeatures" {
					Shared_Imports.push("DecodeSkyProviderHandle".to_string());

					Shared_Imports.push("type SkyBridgeGuard".to_string());

					Shared_Imports.push("type SkyBridgeOrigin".to_string());

					Shared_Imports.push("type SkyBridgeOwner".to_string());

					Shared_Imports.push("type SkyBridgeParameter".to_string());
				}

				let _ = write!(
					Family_Module,

					"import {{ {} }} from \"./Shared.js\";\n\n",

					Shared_Imports.join(", "),
				);

				Family_Module.push_str(&Render_Family(
					Family,

					Family_Policy,

					Rows,

					&mut Local_Errors,
				));

				Ok((format!("SkyBridgeAdapters/{Family}.ts"), Family_Module, Local_Errors))
			},
		)?;

	for (Relative, Family_Module, Local_Errors) in Rendered {
		Errors.extend(Local_Errors);

		Modules.push((Relative, Family_Module));
	}

	// --- installer order and channel ownership rows ----------------------
	if Wanted.contains("SkyBridgeAdapters/InstallerOrder.ts") {
		let mut Installers_Out = String::new();

		Installers_Out.push_str(&Module_Header);

		Installers_Out.push_str(
			"export interface SkyBridgeInstallerRow {\n\treadonly Name: string;\n\treadonly Order: number;\n\treadonly Phase: \"Parallel\" | \"After\";\n\treadonly Families: readonly string[];\n\treadonly Channels: readonly string[];\n}\n\n"
		);

		let mut Installers_List: Vec<Value> = Policy
			.get("Installers")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		Installers_List.sort_by_key(|Row| {
			Row.get("Order").and_then(Value::as_u64).unwrap_or(0)
		});

		let mut Seen_Names: BBTreeSet<String> = BBTreeSet::new();

		let mut Rows_Text: Vec<String> = Vec::new();

		for Row in &Installers_List {
			let Name = Str(Row, "Name");

			let Order = Row.get("Order").and_then(Value::as_u64).unwrap_or(0);

			let Phase = Str(Row, "Phase");

			if Name.is_empty() || !Seen_Names.insert(Name.clone()) {
				Errors.push(format!(
					"Installers: missing or duplicate installer name `{Name}`"
				));

				continue;
			}

			if Phase != "Parallel" && Phase != "After" {
				Errors.push(format!(
					"Installers.{Name}: Phase must be Parallel or After"
				));

				continue;
			}

			let Families_List: Vec<String> = Row
				.get("Families")
				.and_then(Value::as_array)
				.map(|Each| {
					Each.iter()
						.filter_map(Value::as_str)
						.map(str::to_string)
						.collect()
				})
				.unwrap_or_default();

			let mut Channels_List: Vec<String> = Vec::new();

			for Fam in &Families_List {
				if let Some(Fam_Policy) = Families.get(Fam.as_str()) {
					if let Some(Chans) =
						Fam_Policy.get("Channels").and_then(Value::as_array)
					{
						for Chan in Chans {
							let Channel = Str(Chan, "Channel");

							if !Channel.is_empty()
								&& !Channels_List.contains(&Channel)
							{
								Channels_List.push(Channel);
							}
						}
					}
				}
			}

			let Fam_Text = Families_List
				.iter()
				.map(|F| Quote(F))
				.collect::<Vec<_>>()
				.join(", ");

			let Chan_Text = Channels_List
				.iter()
				.map(|C| Quote(C))
				.collect::<Vec<_>>()
				.join(", ");

			Rows_Text.push(format!(
				"\t{{\n\t\tName: {},\n\t\tOrder: {},\n\t\tPhase: {},\n\t\tFamilies: [{}],\n\t\tChannels: [{}]\n\t}}",

				Quote(&Name),

				Order,

				Quote(&Phase),

				Fam_Text,

				Chan_Text
			));
		}

		if Installers_List.is_empty() {
			Errors.push(String::from(
				"Installers: policy declares no installer order rows",
			));
		}

		let _ = write!(
			Installers_Out,
			"export const SkyBridgeInstallers: readonly SkyBridgeInstallerRow[] = [\n{}\n];\n",
			Rows_Text.join(",\n")
		);

		Modules.push((
			"SkyBridgeAdapters/InstallerOrder.ts".to_string(),
			Installers_Out,
		));
	}

	if !Errors.is_empty() {
		return Err(Errors.join("; "));
	}

	// --- compatibility barrel --------------------------------------------
	if Wanted.contains("SkyBridgeAdapters.ts") {
		let mut Barrel = String::new();

		let _ = write!(
			Barrel,
			"// Run: {}\n\
// Check: {} --Check\n\
//\n\
// Source facts: {} (protocol.shapes)\n\
// Ownership rows: {}\n\
// Authored policy: {}\n\
// Schema: {}\n\
// Shapes: {}\n\
// Methods: {}; registration rows: {}\n\
//\n\
// Every method row (parameters, return type, register/event flags, wire name,\n\
// owner, RawRelay, MountainForward, Guard and Origin) is derived from the Rest\n\
// facts and the generated MainThreadProtocol\n\
// rows; the authored policy only names Sky channels, DOM relays, registry keys\n\
// and payload field paths. Do not add hand rows here.\n\
//\n\
// Split layout: Shared.ts (types, provenance, handle map and shared decoders),\n\
// MethodRows.ts (all method and registration rows), and one module per family.\n\
// Consumers that only need one family import that family module directly; this\n\
// barrel re-exports every module for existing consumers.\n\n",
			Constants::Producer,
			Constants::Producer,
			Constants::Facts,
			Constants::Protocol,
			Constants::Policy,
			Constants::Schema,
			Family_Shapes.join(", "),
			Methods.len(),
			Methods.iter().filter(|Row| Row.Registration()).count(),
		);

		Barrel.push_str("export * from \"./SkyBridgeAdapters/Shared.js\";\n\n");

		Barrel.push_str(
			"export * from \"./SkyBridgeAdapters/MethodRows.js\";\n\n",
		);

		Barrel.push_str(
			"export * from \"./SkyBridgeAdapters/InstallerOrder.js\";\n\n",
		);

		for Family in Constants::Family_Order {
			let _ = write!(
				Barrel,
				"export * from \"./SkyBridgeAdapters/{Family}.js\";\n\n"
			);
		}

		Modules.push(("SkyBridgeAdapters.ts".to_string(), Barrel));
	}

	Ok(Modules)
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
