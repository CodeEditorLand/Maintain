//! # Codegen::Generator::SkyBridgeAdapters: emit the typed Sky bridge adapters
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the Rest protocol
//!   facts (`Element/Rest/Generated/Fact/vscode-protocol.json`), the ownership
//!   and wire rows already derived into
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`, and the
//!   authored `Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.
//!   json`; render one TypeScript adapter module with per-family registration
//!   tables, DTO decoders, a typed handle map, and owner/origin guards; write
//!   `Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts` through
//!   `Codegen::Engine::Table::Validate` and `Codegen::Engine::Emit::Write` only
//!   when bytes differ and `DryRun` is false.
//! - `MUST` derive every method row (parameters, return type, register/event
//!   flags, wire name and owner) from the Rest facts plus the generated
//!   MainThreadProtocol rows, never from hand-authored method lists (mechanism:
//!   `Methods_For_Shape` joins facts with `ProtocolRows`).
//! - `MUST` refuse a policy family whose shape is absent from facts, a method
//!   without an owner/wire row, a provider row naming an upstream register
//!   method that does not exist, or an unknown decoder type (mechanism:
//!   collected `Errors` return `Enum::Manifest` before rendering).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives
//!   `DryRun`).
//! - No JSON artifact is emitted: the policy is an authored input overlay and
//!   the typed TypeScript projection is the consumer surface.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered TypeScript beyond the shared table
//!   validator.
//! - Does not publish a new redb row kind; ownership/wire rows stay owned by
//!   `MainThreadProtocol` and are consumed here as generated input.
//! - The policy names Sky channels, DOM relays, registry keys and payload field
//!   paths; all protocol method facts come from Rest.

mod Constants {
	pub const Facts:&str = "Element/Rest/Generated/Fact/vscode-protocol.json";

	pub const Protocol:&str =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	pub const Policy:&str =
		"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json";

	pub const Target:&str =
		"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts";

	pub const Producer:&str = "Maintain Codegen SkyBridgeAdapters";

	pub const Schema:&str = "Land.SkyBridgeAdapters/1";

	pub const Policy_Schema:&str = "Land.SkyBridgeAdaptersPolicy/1";

	pub const Family_Order:[&str; 3] =
		["Diagnostics", "SCM", "LanguageFeatures"];
}

#[derive(Clone)]
struct Parameter_Row {
	Name:String,

	Type:String,

	Optional:bool,

	Rest:bool,
}

#[derive(Clone)]
struct Method_Row {
	Shape:String,

	Method:String,

	Wire:String,

	Owner:String,

	Register:bool,

	Event:bool,

	Return_Type:String,

	Parameters:Vec<Parameter_Row>,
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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let FactsText = std::fs::read_to_string(LandRoot.join(Constants::Facts))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"sky bridge adapters: facts not read: {Why}"
			))
		})?;

	let Facts:Value = serde_json::from_str(&FactsText).map_err(|Why| {
		Enum::Manifest(format!(
			"sky bridge adapters: facts invalid JSON: {Why}"
		))
	})?;

	let ProtocolText = std::fs::read_to_string(
		LandRoot.join(Constants::Protocol),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"sky bridge adapters: MainThreadProtocol rows not read: {Why}"
		))
	})?;

	let PolicyText = std::fs::read_to_string(LandRoot.join(Constants::Policy))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"sky bridge adapters: policy not read: {Why}"
			))
		})?;

	let Policy:Value = serde_json::from_str(&PolicyText).map_err(|Why| {
		Enum::Manifest(format!(
			"sky bridge adapters: policy invalid JSON: {Why}"
		))
	})?;

	let ProtocolRows = Parse_Protocol_Rows(&ProtocolText);

	let Rendered =
		Render(&Facts, &Policy, &ProtocolRows).map_err(Enum::Manifest)?;

	let Text = crate::Codegen::Engine::Table::Validate::Fn(
		"SkyBridgeAdapters",
		&Rendered,
	)?;

	let Emitted = crate::Codegen::Engine::Emit::Write::Fn(
		&LandRoot.join(Constants::Target),
		&Text,
		Constants::Producer,
		DryRun,
		None,
	)?;

	Ok(Emitted.Changed)
}

fn Str(Value:&Value, Key:&str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn Quote(Value:&str) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| "\"\"".to_string())
}

fn Bool(Value:&Value, Key:&str) -> bool {
	Value.get(Key).and_then(Value::as_bool).unwrap_or(false)
}

/// Read `Owner` and `Wire` from each generated MainThreadProtocol method row.
fn Parse_Protocol_Rows(Text:&str) -> BTreeMap<String, (String, String)> {
	let mut Rows:BTreeMap<String, (String, String)> = BTreeMap::new();

	let mut Current:Option<String> = None;

	for Raw in Text.lines() {
		let Line = Raw.trim();

		if let Some(Rest) = Line.strip_suffix(": {") {
			if let Some(Key) =
				Rest.strip_prefix('"').and_then(|Each| Each.strip_suffix('"'))
			{
				if Key.contains('/') {
					Current = Some(Key.to_string());

					continue;
				}
			}
		}

		let Some(Key) = Current.as_ref() else {
			continue;
		};

		if let Some(Rest) = Line.strip_prefix("\"Owner\": \"") {
			if let Some(Value) = Rest.split('"').next() {
				Rows.entry(Key.clone())
					.or_insert_with(|| (String::new(), String::new()))
					.0 = Value.to_string();
			}
		}

		if let Some(Rest) = Line.strip_prefix("\"Wire\": \"") {
			if let Some(Value) = Rest.split('"').next() {
				Rows.entry(Key.clone())
					.or_insert_with(|| (String::new(), String::new()))
					.1 = Value.to_string();
			}
		}
	}

	Rows
}

fn Parameters(Fact:&Value) -> Vec<Parameter_Row> {
	Fact.get("params")
		.and_then(Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.map(|Parameter| {
					Parameter_Row {
						Name:Str(Parameter, "name"),

						Type:Str(Parameter, "type"),

						Optional:Bool(Parameter, "optional"),

						Rest:Bool(Parameter, "rest"),
					}
				})
				.collect()
		})
		.unwrap_or_default()
}

fn Methods_For_Shape(
	Shape:&str,
	Shapes:&Map<String, Value>,
	ProtocolRows:&BTreeMap<String, (String, String)>,
	Errors:&mut Vec<String>,
) -> Vec<Method_Row> {
	let Some(ShapeFact) = Shapes.get(Shape) else {
		Errors.push(format!(
			"policy shape {Shape} is not declared in Rest protocol facts"
		));

		return Vec::new();
	};

	let Some(Methods) = ShapeFact.get("methods").and_then(Value::as_object)
	else {
		Errors.push(format!("facts shape {Shape} has no methods object"));

		return Vec::new();
	};

	let mut Rows = Vec::new();

	for (Method, Fact) in Methods {
		let Key = format!("{Shape}/{Method}");

		let Some((Owner, Wire)) = ProtocolRows.get(&Key) else {
			Errors.push(format!(
				"MainThreadProtocol rows are missing {Key}; run Maintain Codegen MainThreadProtocol first"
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
			Shape:Shape.to_string(),

			Method:Method.clone(),

			Wire:Wire.clone(),

			Owner:Owner.clone(),

			Register:Bool(Fact, "register"),

			Event:Bool(Fact, "event"),

			Return_Type:Fact
				.get("return")
				.and_then(Value::as_str)
				.unwrap_or("unknown")
				.to_string(),

			Parameters:Parameters(Fact),
		});
	}

	Rows
}

fn Render_Parameters(Parameters:&[Parameter_Row], Indent:&str) -> String {
	if Parameters.is_empty() {
		return "[]".to_string();
	}

	let Lines:Vec<String> = Parameters
		.iter()
		.map(|Parameter| {
			format!(
				"{Indent}\t{{ \"Name\": {}, \"Type\": {}, \"Optional\": {}, \"Rest\": {} }}",
				Quote(&Parameter.Name),
				Quote(&Parameter.Type),
				Parameter.Optional,
				Parameter.Rest,
			)
		})
		.collect();

	format!("[\n{}\n{Indent}]", Lines.join(",\n"))
}

fn Render_Method_Row(Row:&Method_Row, Indent:&str) -> String {
	format!(
		"{Indent}{}: {{\n\
{Indent}\t\"Shape\": {},\n\
{Indent}\t\"Method\": {},\n\
{Indent}\t\"Wire\": {},\n\
{Indent}\t\"Owner\": {},\n\
{Indent}\t\"Register\": {},\n\
{Indent}\t\"Event\": {},\n\
{Indent}\t\"Parameters\": {},\n\
{Indent}\t\"ReturnType\": {}\n\
{Indent}}}",
		Quote(&format!("{}/{}", Row.Shape, Row.Method)),
		Quote(&Row.Shape),
		Quote(&Row.Method),
		Quote(&Row.Wire),
		Quote(&Row.Owner),
		Row.Register,
		Row.Event,
		Render_Parameters(&Row.Parameters, &format!("{Indent}\t")),
		Quote(&Row.Return_Type),
	)
}

fn Render_Method_Item(Row:&Method_Row, Indent:&str) -> String {
	format!(
		"{Indent}{{\n\
{Indent}\t\"Shape\": {},\n\
{Indent}\t\"Method\": {},\n\
{Indent}\t\"Wire\": {},\n\
{Indent}\t\"Owner\": {},\n\
{Indent}\t\"Register\": {},\n\
{Indent}\t\"Event\": {},\n\
{Indent}\t\"Parameters\": {},\n\
{Indent}\t\"ReturnType\": {}\n\
{Indent}}}",
		Quote(&Row.Shape),
		Quote(&Row.Method),
		Quote(&Row.Wire),
		Quote(&Row.Owner),
		Row.Register,
		Row.Event,
		Render_Parameters(&Row.Parameters, &format!("{Indent}\t")),
		Quote(&Row.Return_Type),
	)
}

fn Uniform_Owner(Rows:&[Method_Row]) -> Option<String> {
	let First = Rows.first()?.Owner.clone();

	Rows.iter().all(|Row| Row.Owner == First).then_some(First)
}

fn Render_Channel(Row:&Value, Indent:&str) -> String {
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

fn Access(Path:&Value) -> Option<String> {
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

		Out.push_str(&format!("?.{Name}"));
	}

	Some(Out)
}

fn Predicate(Type_Kind:&str, Expression:&str) -> String {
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

fn Annotation(Type_Kind:&str) -> &'static str {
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
	Family:&str,
	Payload:&Value,
	Errors:&mut Vec<String>,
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
	Family:&str,
	Family_Policy:&Value,
	Rows:&[Method_Row],
	Errors:&mut Vec<String>,
) -> String {
	let Shape = Str(Family_Policy, "Shape");

	let Uniform = Uniform_Owner(Rows);

	let Stock_Owns = Uniform.as_deref() != Some("Mountain");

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

	let Channel_Lines:Vec<String> =
		Channels.iter().map(|Row| Render_Channel(Row, "\t")).collect();

	Out.push_str(&format!(
		"export const Sky{Family}Channels: readonly SkyBridgeChannelRow[] = [\n{}\n];\n\n",
		Channel_Lines.join(",\n"),
	));

	// --- owner/origin guard ----------------------------------------------
	if Stock_Owns {
		Out.push_str(&format!(
			"export const Sky{Family}ShouldProject = (Owner: string, NativeExtensionHostOwns: boolean): boolean => {{\n\
\tif (NativeExtensionHostOwns && !Owner.startsWith(\"$\")) return false;\n\
\n\
\treturn true;\n\
}};\n\n"
		));
	} else {
		Out.push_str(&format!(
			"export const Sky{Family}ShouldProject = (_Owner: string, _NativeExtensionHostOwns: boolean): boolean => {{\n\
\treturn true;\n\
}};\n\n"
		));
	}

	// --- language-feature provider registration rows ---------------------
	if Family == "LanguageFeatures" {
		let Providers = Family_Policy
			.get("Providers")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut Provider_Lines = Vec::new();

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

			Provider_Lines.push(format!(
				"\t{{\n\
\t\t\"RegistryKey\": {},\n\
\t\t\"Provide\": {},\n\
\t\t\"UpstreamRegister\": {},\n\
\t\t\"Wire\": {},\n\
\t\t\"Owner\": {},\n\
\t\t\"Parameters\": {}\n\
\t}}",
				Quote(&Registry_Key),
				Quote(&Provide),
				Quote(&Upstream),
				Quote(&Row.Wire),
				Quote(&Row.Owner),
				Render_Parameters(&Row.Parameters, "\t\t"),
			));
		}

		Out.push_str(&format!(
			"export type SkyLanguageFeatureRegistryKey = {};\n\n\
export interface SkyLanguageFeatureProviderRow {{\n\
\treadonly RegistryKey: SkyLanguageFeatureRegistryKey;\n\
\treadonly Provide: string;\n\
\treadonly UpstreamRegister: string;\n\
\treadonly Wire: string;\n\
\treadonly Owner: SkyBridgeOwner;\n\
\treadonly Parameters: readonly SkyBridgeParameter[];\n\
}}\n\n\
export const SkyLanguageFeatureProviderRows: readonly SkyLanguageFeatureProviderRow[] = [\n{}\n];\n\n",
			Keys.join(" | "),
			Provider_Lines.join(",\n"),
		));
	}

	// --- family adapter object -------------------------------------------
	let mut Properties = vec![format!("\tShape: {}", Quote(&Shape))];

	if let Some(Owner) = &Uniform {
		Properties.push(format!("\tOwner: {}", Quote(Owner)));
	}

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

		let Handle_Keys:Vec<String> = Family_Policy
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

	Out.push_str(&format!(
		"export const Sky{Family}Adapter = {{\n{}\n}} as const;\n\n",
		Properties.join(",\n"),
	));

	Out
}

fn Render(
	Facts:&Value,
	Policy:&Value,
	ProtocolRows:&BTreeMap<String, (String, String)>,
) -> Result<String, String> {
	if Policy.get("Schema").and_then(Value::as_str)
		!= Some(Constants::Policy_Schema)
	{
		return Err(format!(
			"policy: expected Schema {}",
			Constants::Policy_Schema
		));
	}

	let Shapes = Facts
		.get("protocol")
		.and_then(|Protocol| Protocol.get("shapes"))
		.and_then(Value::as_object)
		.ok_or_else(|| {
			"protocol facts: missing `protocol.shapes`".to_string()
		})?;

	let Families = Policy
		.get("Families")
		.and_then(Value::as_object)
		.ok_or_else(|| "policy: missing `Families`".to_string())?;

	let mut Errors:Vec<String> = Vec::new();

	let mut Methods:Vec<Method_Row> = Vec::new();

	let mut Per_Family:BTreeMap<String, Vec<Method_Row>> = BTreeMap::new();

	for Family in Constants::Family_Order {
		let Some(Family_Policy) = Families.get(Family) else {
			Errors.push(format!("policy: missing family {Family}"));

			continue;
		};

		let Shape = Str(Family_Policy, "Shape");

		let Rows = Methods_For_Shape(&Shape, Shapes, ProtocolRows, &mut Errors);

		Per_Family.insert(Family.to_string(), Rows.clone());

		Methods.extend(Rows);
	}

	if !Errors.is_empty() {
		return Err(Errors.join("; "));
	}

	let mut Out = String::new();

	Out.push_str(&format!(
		"// Generated by {}; do not edit.\n\
// Run: {}\n\
// Check: {} --Check\n\
//\n\
// Source facts: {} (protocol.shapes)\n\
// Ownership rows: {}\n\
// Authored policy: {}\n\
// Schema: {}\n\
// Shapes: MainThreadDiagnosticsShape, MainThreadSCMShape, MainThreadLanguageFeaturesShape\n\
// Methods: {}; registration rows: {}\n\
//\n\
// Every method row (parameters, return type, register/event flags, wire name,\n\
// owner) is derived from the Rest facts and the generated MainThreadProtocol\n\
// rows; the authored policy only names Sky channels, DOM relays, registry keys\n\
// and payload field paths. Do not add hand rows here.\n\n",
		Constants::Producer,
		Constants::Producer,
		Constants::Producer,
		Constants::Facts,
		Constants::Protocol,
		Constants::Policy,
		Constants::Schema,
		Methods.len(),
		Methods.iter().filter(|Row| Row.Registration()).count(),
	));

	Out.push_str(
		"export type SkyBridgeOwner = \"StockRenderer\" | \"Mountain\" | \"Split\";\n\n\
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
export interface SkyBridgeAdaptersProvenance {\n\
\treadonly Schema: string;\n\
\treadonly Producer: string;\n\
\treadonly FactsPath: string;\n\
\treadonly ProtocolRowsPath: string;\n\
\treadonly PolicyPath: string;\n\
\treadonly MethodCount: number;\n\
\treadonly RegistrationCount: number;\n\
}\n\n",
	);

	Out.push_str(&format!(
		"export const SkyBridgeAdaptersProvenance: SkyBridgeAdaptersProvenance = {{\n\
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
	));

	let Method_Lines:Vec<String> =
		Methods.iter().map(|Row| Render_Method_Row(Row, "\t")).collect();

	Out.push_str(&format!(
		"export const SkyBridgeMethodRows: Readonly<Record<string, SkyBridgeMethodRow>> = {{\n{}\n}};\n\n",
		Method_Lines.join(",\n"),
	));

	let Registration_Lines:Vec<String> = Methods
		.iter()
		.filter(|Row| Row.Registration())
		.map(|Row| Render_Method_Item(Row, "\t"))
		.collect();

	Out.push_str(&format!(
		"export const SkyBridgeRegistrationRows: readonly SkyBridgeMethodRow[] = [\n{}\n];\n\n",
		Registration_Lines.join(",\n"),
	));

	Out.push_str(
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

	for Family in Constants::Family_Order {
		let Some(Family_Policy) = Families.get(Family) else {
			continue;
		};

		let Some(Rows) = Per_Family.get(Family) else {
			continue;
		};

		Out.push_str(&Render_Family(Family, Family_Policy, Rows, &mut Errors));
	}

	if !Errors.is_empty() {
		return Err(Errors.join("; "));
	}

	Ok(Out)
}

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::Runtime::Error::{Enum, Result::Type};
