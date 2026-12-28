//! # Codegen::Generator::MainThreadProtocol: emit the Cocoon MainThread wire, ownership and parameter-shape table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`) and the authored
//!   `Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy. json`,
//!   derive one row for every upstream `MainThread*Shape` method (wire name,
//!   ownership, parameter shape, payload mapping), render the TypeScript module
//!   through `Codegen::Engine::Table::Validate`, and write
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` through
//!   `Codegen::Engine::Emit::Write` only when bytes differ and `DryRun` is
//!   false.
//! - `Fn` also publishes the same derived rows into the shared redb
//!   derived-knowledge store (`<LandRoot>/Target/Knowledge.redb`,
//!   `Kind::MainThreadProtocol`) through `Store::Derived::Publish::Fn` after a
//!   real emit (`DryRun` false). One row per protocol method id
//!   (`Shape/Method`) carries `Direction`, `Request`, `Response`,
//!   `ParameterShape` (text list), `Owner`, `Policy`, `Async` (flag),
//!   `Channels` (text list) plus `Shape`, `Method`, `Wire`, `TypeNames`,
//!   `ReturnVoid`, `Event`, `Register`, `Payload`, `RawRelay`,
//!   `MountainForward`, `StockReply`, `MountainReply`, `RequiresReplyRouting`,
//!   `EventForwarding`, `Refresh`, `SideEffect`, `ProviderIdOwner`,
//!   `ObjectKey`, `Guard` and `Origin`; provenance is
//!   `Maintain.Codegen.MainThreadProtocol` and the source digest is the SHA-256
//!   of the protocol facts and authored policy bytes. A dry run never writes
//!   the store.
//! - No JSON artifact is emitted for the protocol table: the Rest protocol
//!   facts and the authored Cocoon policy are inputs only, and the typed
//!   TypeScript projection stays the compile-time consumer surface.
//! - `MUST` refuse an unreviewed MainThread shape, a stale wire override or
//!   legacy row, a payload mapping whose argument index is out of range without
//!   an explicit `AllowOutOfRangeArguments` drift flag, an ambiguous bare-name
//!   payload mapping, an unclassified or implicit `Split` ownership, and a row
//!   that raw-relays and Mountain-forwards without an explicit non-overlapping
//!   side-effect contract (mechanism: collected `Errors` return
//!   `Enum::Manifest` before rendering).
//! - `MUST` derive every row from facts plus authored policy, never from the
//!   committed generated module (mechanism: only facts and policy are read).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives
//!   `DryRun`).
//!
//! ## Limits
//!
//! - Does not switch Relay runtime imports; the Cocoon runtime owner wires
//!   `RelayMethod`/`RelayParameters` to the generated module.
//! - Does not compile-check the rendered TypeScript beyond the shared table
//!   validator.
//! - The derived rows carry the ownership/wire/payload decisions already
//!   derived here; they do not replace the typed TypeScript projection.
//! - Not yet compiled or registered in a built Maintain binary in this lane;
//!   registration is in `Generator.rs`, `Engine/Verb.rs`, `Engine/Run.rs` and
//!   `Engine/All/Operations.rs`.

mod Constants {
	pub const Facts:&str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

	pub const Policy:&str =
		"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json";

	pub const Target:&str =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	pub const Producer:&str = "Maintain Codegen MainThreadProtocol";

	pub const Provenance:&str = "Maintain.Codegen.MainThreadProtocol";

	pub const Direction:&str = "ExtHostToMainThread";

	pub const StockRoot:&str =
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser";
}

/// Emit the generated MainThread protocol table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts or policy cannot be read, parsed or
/// derived, or when the rendered table or write is refused.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!(
				"main-thread protocol: facts not read: {Why}"
			))
		})?;

	let FactsText = serde_json::to_string(&Facts).map_err(|Why| {
		Enum::Manifest(format!("main-thread protocol: facts invalid: {Why}"))
	})?;

	let PolicyText = std::fs::read_to_string(LandRoot.join(Constants::Policy))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"main-thread protocol: policy not read: {Why}"
			))
		})?;

	let Policy:Value = serde_json::from_str(&PolicyText).map_err(|Why| {
		Enum::Manifest(format!(
			"main-thread protocol: policy invalid JSON: {Why}"
		))
	})?;

	let mut Digest_Input = FactsText.into_bytes();

	Digest_Input.extend_from_slice(PolicyText.as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let (Rendered, Derived_Rows) =
		Render(LandRoot, &Facts, &Policy, &Source_Digest)
			.map_err(Enum::Manifest)?;

	let Text = crate::Codegen::Engine::Table::Validate::Fn(
		"MainThreadProtocol",

		&Rendered,
	)?;

	let Emitted = crate::Codegen::Engine::Emit::Write::Fn(
		&LandRoot.join(Constants::Target),

		&Text,

		Constants::Producer,

		DryRun,

		None,
	)?;

	if !DryRun {
		Publish(
			&LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const),

			&Derived_Rows,
		)
		.map_err(|Why| {
			Enum::Manifest(format!("main-thread protocol derived store: {Why}"))
		})?;
	}

	Ok(Emitted.Changed)
}

fn Str(Value:&Value, Key:&str) -> String {

	Value.get(Key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn Strings(Value:Option<&Value>) -> BTreeSet<String> {

	Value
		.and_then(Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(|Row| Row.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

fn List(Value:Option<&Value>) -> Vec<String> {

	Value
		.and_then(Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(|Row| Row.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

fn IsOwner(Owner:&str) -> bool {

	matches!(Owner, "StockRenderer" | "Mountain" | "Split")
}

fn Bare_Method(Method:&str) -> &str {

	Method.strip_prefix('$').unwrap_or(Method)
}

fn Is_Event_Like(
	Method:&str,

	Fact:&Store::Upstream::VSCodeProtocolMethod::Type,
) -> bool {

	Fact.Event || Method.starts_with("$emit")
}

fn Word_Parts(Text:&str) -> Vec<String> {

	let mut Parts:Vec<String> = Vec::new();

	let mut Current = String::new();

	let Characters:Vec<char> = Text.chars().collect();

	for (Position, Character) in Characters.iter().enumerate() {
		if Character.is_ascii_uppercase()

			&& Position > 0
			&& (Characters[Position - 1].is_ascii_lowercase()
				|| Characters[Position - 1].is_ascii_digit())

		{
			if !Current.is_empty() {
				Parts.push(Current.clone());

				Current.clear();
			}
		}

		if Character.is_ascii_alphanumeric() {
			Current.push(Character.to_ascii_lowercase());
		}
	}

	if !Current.is_empty() {
		Parts.push(Current);
	}

	Parts
}

fn Shape_Core(Shape:&str) -> String {

	let Without_Prefix = Shape.strip_prefix("MainThread").unwrap_or(Shape);

	let Without_Digits = Without_Prefix
		.trim_end_matches(|Character:char| Character.is_ascii_digit());

	Without_Digits.strip_suffix("Shape").unwrap_or(Without_Digits).to_string()
}

fn Object_Key(Shape:&str) -> String {

	let Core = Shape_Core(Shape);

	let Parts = Word_Parts(&Core);

	if Parts.is_empty() { Core.to_ascii_lowercase() } else { Parts.join(".") }
}

fn Side_Effect_Of(
	Method:&str,

	Fact:&Store::Upstream::VSCodeProtocolMethod::Type,

	Owner:&str,
) -> String {

	if Owner == "Split" {
		return "NonOverlapping".to_string();
	}

	if Is_Event_Like(Method, Fact) {
		return "None".to_string();
	}

	let Lower = Bare_Method(Method).to_ascii_lowercase();

	let Query = [
		"get", "list", "search", "resolve", "compute", "count", "fetch",

		"stat", "read", "check", "is", "has", "find", "query", "select",

		"report", "provide", "tokens", "fileis", "as", "custom", "validate",

		"trystart", "load", "lookup",
	];

	let Effect = [
		"register",

		"unregister",

		"update",

		"set",

		"dispose",

		"delete",

		"remove",

		"save",

		"open",

		"close",

		"show",

		"hide",

		"reveal",

		"create",

		"execute",

		"start",

		"stop",

		"run",

		"write",

		"copy",

		"rename",

		"mkdir",

		"postmessage",

		"send",

		"fire",

		"apply",

		"tryapply",

		"tryset",

		"tryshow",

		"tryhide",

		"tryreveal",

		"tryinsert",

		"trycreate",

		"tryopen",

		"trysave",

		"change",

		"splice",

		"add",

		"append",

		"publish",

		"handle",

		"complete",

		"terminate",

		"acquire",

		"release",

		"transfer",

		"prompt",

		"wait",

		"fork",

		"request",

		"ensure",

		"activate",

		"deactivate",

		"initialize",

		"finish",

		"mark",

		"subscribe",

		"unsubscribe",

		"reconcile",

		"disable",

		"enable",

		"edit",

		"move",

		"swap",

		"split",

		"join",
	];

	let Is_Query = Query.iter().any(|Prefix| Lower.starts_with(Prefix));

	let Is_Effect = Effect.iter().any(|Prefix| Lower.starts_with(Prefix));

	if Is_Query && !Is_Effect {
		return "None".to_string();
	}

	if Owner == "Mountain" {
		"MountainOnly".to_string()
	} else {
		"StockOnly".to_string()
	}
}

fn Event_Forwarding_Of(
	Event_Like:bool,

	Owner:&str,

	Has_Refresh:bool,
) -> String {

	if !Event_Like {
		return "None".to_string();
	}

	if Has_Refresh {
		return "RefreshRoute".to_string();
	}

	if Owner == "StockRenderer" {
		"RawOnly".to_string()
	} else {
		"MountainAndSky".to_string()
	}
}

fn Guard_Of(Owner:&str) -> Value {

	match Owner {
		"StockRenderer" => {
			json!({"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"})
		},

		"Mountain" => {
			json!({"Condition": "OriginExtHost", "YieldTo": "Mountain"})
		},

		_ => Value::Null,
	}
}

fn Is_Valid_Side_Effect(Value:&str) -> bool {

	matches!(Value, "None" | "StockOnly" | "MountainOnly" | "NonOverlapping")
}

fn Is_Valid_Event_Forwarding(Value:&str) -> bool {

	matches!(Value, "None" | "RawOnly" | "MountainAndSky" | "RefreshRoute")
}

fn Is_Valid_Origin(Value:&str) -> bool {

	matches!(
		Value,

		"ExtHost" | "MountainNative" | "Wind" | "Test" | "Native" | "Any"
	)
}

fn Validate_Refresh_Route(Key:&str, Route:&Value, Errors:&mut Vec<String>) {

	if !Route.is_object() {
		Errors.push(format!(
			"Ownership.RefreshRoutes.{Key}: Refresh must be an object with Feature, SkyChannel and MountainEffect"
		));

		return;
	}

	for Field in ["Feature", "SkyChannel", "MountainEffect"] {
		if Str(Route, Field).is_empty() {
			Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: {Field} must be a non-empty string"
			));
		}
	}
}

fn Validate_Contract(Key:&str, Row:&Value, Errors:&mut Vec<String>) {

	let Owner = Str(Row, "Owner");

	let RawRelay =
		Row.get("RawRelay").and_then(Value::as_bool).unwrap_or(false);

	let MountainForward =
		Row.get("MountainForward").and_then(Value::as_bool).unwrap_or(false);

	let StockReply = Str(Row, "StockReply");

	let MountainReply = Str(Row, "MountainReply");

	let RequiresReplyRouting = Row
		.get("RequiresReplyRouting")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	let SideEffect = Str(Row, "SideEffect");

	let EventForwarding = Str(Row, "EventForwarding");

	let Origin = Str(Row, "Origin");

	let ObjectKey = Str(Row, "ObjectKey");

	let Returns_Value = Str(Row, "ReturnType") != "void";

	let EventLike = Row.get("Event").and_then(Value::as_bool).unwrap_or(false)

		|| Str(Row, "Method").starts_with("$emit");

	let Register =
		Row.get("Register").and_then(Value::as_bool).unwrap_or(false);

	if !IsOwner(&Owner) {
		Errors.push(format!("contract for {Key}: invalid Owner {Owner}"));
	}

	if !matches!(StockReply.as_str(), "None" | "AwaitRenderer") {
		Errors.push(format!(
			"contract for {Key}: invalid StockReply {StockReply}"
		));
	}

	if !matches!(MountainReply.as_str(), "None" | "RelayResult") {
		Errors.push(format!(
			"contract for {Key}: invalid MountainReply {MountainReply}"
		));
	}

	if !Is_Valid_Side_Effect(&SideEffect) {
		Errors.push(format!(
			"contract for {Key}: invalid SideEffect {SideEffect}"
		));
	}

	if !Is_Valid_Event_Forwarding(&EventForwarding) {
		Errors.push(format!(
			"contract for {Key}: invalid EventForwarding {EventForwarding}"
		));
	}

	if !Is_Valid_Origin(&Origin) {
		Errors.push(format!("contract for {Key}: invalid Origin {Origin}"));
	}

	if RawRelay != (Owner != "Mountain") {
		Errors.push(format!(
			"contract for {Key}: RawRelay must be true iff Owner is not Mountain"
		));
	}

	if MountainForward != (Owner == "Mountain" || Owner == "Split") {
		Errors.push(format!(
			"contract for {Key}: MountainForward must be true iff Owner is Mountain or Split"
		));
	}

	if StockReply == "AwaitRenderer"
		&& !(Owner == "StockRenderer" && Returns_Value)

	{
		Errors.push(format!(
			"contract for {Key}: StockReply AwaitRenderer requires a non-void ReturnType StockRenderer row"
		));
	}

	if MountainReply == "RelayResult"
		&& !(Owner == "Mountain" || Owner == "Split")

	{
		Errors.push(format!(
			"contract for {Key}: MountainReply RelayResult requires a Mountain or Split row"
		));
	}

	if RequiresReplyRouting
		!= (StockReply == "AwaitRenderer"
			|| (MountainReply == "RelayResult" && Returns_Value))

	{
		Errors.push(format!(
			"contract for {Key}: RequiresReplyRouting disagrees with StockReply/MountainReply"
		));
	}

	if RawRelay
		&& MountainForward
		&& !(Owner == "Split" && SideEffect == "NonOverlapping")

	{
		Errors.push(format!(
			"contract for {Key}: RawRelay and MountainForward are both true without an explicit non-overlapping side-effect contract (Owner=Split, SideEffect=NonOverlapping)"
		));
	}

	if Owner == "Split"
		&& !(RawRelay && MountainForward && SideEffect == "NonOverlapping")

	{
		Errors.push(format!(
			"contract for {Key}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
		));
	}

	if Owner == "StockRenderer"
		&& !matches!(SideEffect.as_str(), "None" | "StockOnly")

	{
		Errors.push(format!(
			"contract for {Key}: StockRenderer requires SideEffect None or StockOnly"
		));
	}

	if Owner == "Mountain"
		&& !matches!(SideEffect.as_str(), "None" | "MountainOnly")

	{
		Errors.push(format!(
			"contract for {Key}: Mountain requires SideEffect None or MountainOnly"
		));
	}

	if EventLike && EventForwarding == "None" {
		Errors.push(format!(
			"contract for {Key}: event/emit row requires an EventForwarding decision"
		));
	}

	if !EventLike && EventForwarding != "None" {
		Errors.push(format!(
			"contract for {Key}: non-event row must have EventForwarding None"
		));
	}

	let Has_Refresh =
		Row.get("Refresh").map(|Each| !Each.is_null()).unwrap_or(false);

	if (EventForwarding == "RefreshRoute") != Has_Refresh {
		Errors.push(format!(
			"contract for {Key}: Refresh must be present exactly when EventForwarding is RefreshRoute"
		));
	}

	if EventForwarding == "RefreshRoute" {
		if let Some(Route) = Row.get("Refresh") {
			Validate_Refresh_Route(Key, Route, Errors);
		}
	}

	let Has_Provider =
		Row.get("ProviderIdOwner").map(|Each| !Each.is_null()).unwrap_or(false);

	if Register != Has_Provider {
		Errors.push(format!(
			"contract for {Key}: ProviderIdOwner must be present exactly for Register rows"
		));
	}

	if Has_Provider {
		if let Some(Provider) = Row.get("ProviderIdOwner") {
			if Str(Provider, "Namespace").is_empty()

				|| Str(Provider, "Key").is_empty()

			{
				Errors.push(format!(
					"contract for {Key}: ProviderIdOwner needs Namespace and Key"
				));
			}

			if !matches!(
				Str(Provider, "MintedBy").as_str(),

				"Stock" | "Mountain" | "Sky"
			) {
				Errors.push(format!(
					"contract for {Key}: ProviderIdOwner.MintedBy must be Stock, Mountain or Sky"
				));
			}
		}
	}

	if ObjectKey.is_empty() {
		Errors.push(format!("contract for {Key}: ObjectKey must be non-empty"));
	}

	let Guard = Row.get("Guard").cloned().unwrap_or(Value::Null);

	if Owner == "Split" {
		if !Guard.is_null() {
			Errors.push(format!(
				"contract for {Key}: Split rows must not carry a yield Guard"
			));
		}
	} else if Guard.is_null() {
		Errors.push(format!(
			"contract for {Key}: Owner {Owner} requires a generated Guard"
		));
	} else {
		let Condition = Str(&Guard, "Condition");

		let YieldTo = Str(&Guard, "YieldTo");

		if !matches!(
			Condition.as_str(),

			"NativeExtensionHostRPC" | "OriginExtHost"
		) {
			Errors.push(format!(
				"contract for {Key}: Guard.Condition invalid {Condition}"
			));
		}

		if !matches!(YieldTo.as_str(), "Stock" | "Mountain") {
			Errors.push(format!(
				"contract for {Key}: Guard.YieldTo invalid {YieldTo}"
			));
		}
	}
}

fn Params(Fact:&Store::Upstream::VSCodeProtocolMethod::Type) -> Vec<Value> {

	Fact.Params
		.iter()
		.map(|Param| {
			json!({
				"Name": Param.Name,
				"Optional": Param.Optional,
				"Rest": Param.Rest,
				"Type": Param.Type,
			})
		})
		.collect()
}

fn ValidatePayload(
	Key:&str,

	Mapping:&Value,

	Parameters:&[Value],

	Errors:&mut Vec<String>,
) -> Option<Value> {

	let Kind = Str(Mapping, "Kind");

	let AllowOutOfRange = Mapping
		.get("AllowOutOfRangeArguments")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	match Kind.as_str() {
		"Object" => {
			let mut Fields = Map::new();

			if let Some(Source) =
				Mapping.get("Fields").and_then(Value::as_object)

			{
				for (Field, RawIndex) in Source {
					let Parsed = RawIndex.as_u64();

					let Index = Parsed.unwrap_or(u64::MAX);

					if Parsed.is_none()

						|| (Index as usize >= Parameters.len()
							&& !AllowOutOfRange)

					{
						Errors.push(format!(
							"PayloadShapes.{Key}: field {Field} references argument {Index}, but upstream has {} parameter(s); fix the mapping or set AllowOutOfRangeArguments with a documented reason",

							Parameters.len()
						));
					}

					Fields.insert(Field.clone(), json!(Index));
				}
			}

			Some(json!({ "Fields": Value::Object(Fields), "Kind": "Object" }))
		},

		"ChatBuffers" => {
			let Index = Mapping
				.get("ArgumentIndex")
				.and_then(Value::as_u64)
				.unwrap_or(u64::MAX);

			if Index as usize >= Parameters.len() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ChatBuffers ArgumentIndex {Index} is outside {} upstream parameter(s)",

					Parameters.len()
				));
			}

			Some(json!({ "ArgumentIndex": Index, "Kind": "ChatBuffers" }))
		},

		"ShowTextDocument" => {
			if Parameters.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ShowTextDocument requires at least one parameter"
				));
			}

			Some(json!({ "Kind": "ShowTextDocument" }))
		},

		"Positional" => Some(json!({ "Kind": "Positional" })),

		_ => {
			Errors.push(format!("PayloadShapes.{Key}: unknown Kind {Kind}"));

			None
		},
	}
}

fn Render(
	LandRoot:&Path,

	Facts:&Store::Upstream::VSCodeProtocol::Fact,

	Policy:&Value,

	Source_Digest:&str,
) -> Result<(String, Vec<Store::Derived::Row::Type>), String> {

	let mut Errors:Vec<String> = Vec::new();

	if Policy.get("Schema").and_then(Value::as_str)

		!= Some("Land.MainThreadProtocolPolicy/1")

	{
		return Err("policy: expected Schema Land.MainThreadProtocolPolicy/1"
			.to_string());
	}

	let mut Upstream:BTreeMap<
		String,

		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),

	> = BTreeMap::new();

	for Shape in Facts.Shapes.iter() {
		if !Shape.Name.starts_with("MainThread") {
			continue;
		}

		for Method in Facts.Shape_Methods(&Shape.Name) {
			Upstream.insert(
				format!("{}/{}", Shape.Name, Method.Method),

				(Shape.Name.clone(), Method.Method.clone(), Method.clone()),
			);
		}
	}

	// --- wire names ------------------------------------------------------
	let Wire = Policy.get("WireDerivation").cloned().unwrap_or(Value::Null);

	let SCMSurfaces = List(Wire.get("SCMSurfaces"));

	let AmbiguousNames = List(Wire.get("AmbiguousNames"));

	let WireOverrides = Wire.get("WireOverrides").and_then(Value::as_object);

	let LegacyWireRows = Wire.get("LegacyWireRows").and_then(Value::as_object);

	let mut MethodTable:BTreeMap<String, String> = BTreeMap::new();

	for (Key, (Shape, Method, _)) in &Upstream {
		let Bare = Method.strip_prefix('$').unwrap_or(Method);

		let WireName = match WireOverrides.and_then(|Rows| Rows.get(Key)) {
			Some(Override) => {
				let Name = Str(Override, "Wire");

				if Name.is_empty() {
					Errors.push(format!(
						"WireOverrides.{Key}: Wire must be a non-empty string"
					));
				}

				Name
			},

			None if SCMSurfaces.contains(Shape) && Method.starts_with('$') => {
				format!("$scm:{Bare}")
			},

			None if AmbiguousNames.iter().any(|Name| Name == Bare) => {
				format!("{Shape}.{Bare}")
			},

			None => Bare.to_string(),
		};

		MethodTable.insert(Key.clone(), WireName);
	}

	if let Some(Rows) = WireOverrides {
		for Key in Rows.keys() {
			if !Upstream.contains_key(Key) {
				Errors.push(format!(
					"WireOverrides.{Key}: method is not declared in upstream MainThread facts; move it to LegacyWireRows or remove it"
				));
			}

			if Rows
				.get(Key)
				.and_then(|Row| Row.get("Legacy"))
				.and_then(Value::as_bool)

				== Some(true)

			{
				Errors.push(format!(
					"WireOverrides.{Key}: Legacy belongs in LegacyWireRows, not WireOverrides"
				));
			}
		}
	}

	if let Some(Rows) = LegacyWireRows {
		for (Key, Row) in Rows {
			if Upstream.contains_key(Key) {
				Errors.push(format!(
					"LegacyWireRows.{Key}: method is now declared upstream; move it to WireOverrides or remove it"
				));
			}

			let Name = Str(Row, "Wire");

			if Name.is_empty() {
				Errors.push(format!(
					"LegacyWireRows.{Key}: Wire must be a non-empty string"
				));
			}

			MethodTable.insert(Key.clone(), Name);
		}
	}

	// --- ownership policy (authored exceptions only) ---------------------
	let Ownership = Policy.get("Ownership").cloned().unwrap_or(Value::Null);

	let Ownership_Section = if Ownership.is_null() {
		Map::new()
	} else if let Some(Section) = Ownership.as_object() {
		for Section_Key in Section.keys() {
			if !matches!(
				Section_Key.as_str(),

				"Exceptions" | "RefreshRoutes" | "RawMethodContracts"
			) {
				Errors.push(format!(
					"Ownership.{Section_Key}: unknown section; expected Exceptions, RefreshRoutes or RawMethodContracts"
				));
			}
		}

		Section.clone()
	} else {
		return Err(
			"policy: Ownership must be an object with Exceptions, RefreshRoutes and RawMethodContracts"
				.to_string(),
		);
	};

	let Ownership_Exceptions =
		Ownership_Section.get("Exceptions").and_then(Value::as_object);

	let Refresh_Routes =
		Ownership_Section.get("RefreshRoutes").and_then(Value::as_object);

	let Raw_Method_Contracts =
		Ownership_Section.get("RawMethodContracts").and_then(Value::as_object);

	if let Some(Rows) = Ownership_Exceptions {
		for (Key, Row) in Rows {
			if !Upstream.contains_key(Key) {
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: stale exception; no upstream MainThread method matches"
				));

				continue;
			}

			let Reason = Str(Row, "Reason");

			if Reason.is_empty() {
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: exception needs a Reason"
				));
			}

			let Owner = Row.get("Owner").and_then(Value::as_str).unwrap_or("");

			if !IsOwner(Owner) {
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: Owner must be StockRenderer, Mountain or Split"
				));
			}

			if Owner == "Split"
				&& Row.get("SideEffect").and_then(Value::as_str)

					!= Some("NonOverlapping")

			{
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: Split requires SideEffect NonOverlapping and a documented non-overlapping side-effect contract"
				));
			}

			if let Some(SideEffect) =
				Row.get("SideEffect").and_then(Value::as_str)

			{
				if !Is_Valid_Side_Effect(SideEffect) {
					Errors.push(format!(
						"Ownership.Exceptions.{Key}: unknown SideEffect {SideEffect}"
					));
				}
			}

			if let Some(Origin) = Row.get("Origin").and_then(Value::as_str) {
				if !Is_Valid_Origin(Origin) {
					Errors.push(format!(
						"Ownership.Exceptions.{Key}: unknown Origin {Origin}"
					));
				}
			}

			if let Some(Guard) = Row.get("Guard") {
				if !Guard.is_null() {
					let Condition = Str(Guard, "Condition");

					let YieldTo = Str(Guard, "YieldTo");

					if !matches!(
						Condition.as_str(),

						"NativeExtensionHostRPC" | "OriginExtHost"
					) || !matches!(YieldTo.as_str(), "Stock" | "Mountain")

					{
						Errors.push(format!(
							"Ownership.Exceptions.{Key}: Guard must name Condition NativeExtensionHostRPC|OriginExtHost and YieldTo Stock|Mountain"
						));
					}
				}
			}

			if let Some(Provider) = Row.get("ProviderIdOwner") {
				if !Provider.is_null()

					&& (Str(Provider, "Namespace").is_empty()
						|| Str(Provider, "Key").is_empty()
						|| !matches!(
							Str(Provider, "MintedBy").as_str(),

							"Stock" | "Mountain" | "Sky"
						)) {
					Errors.push(format!(
						"Ownership.Exceptions.{Key}: ProviderIdOwner needs Namespace, MintedBy Stock|Mountain|Sky and Key"
					));
				}
			}
		}
	}

	if let Some(Routes) = Refresh_Routes {
		for (Key, Route) in Routes {
			if !Upstream.contains_key(Key) {
				Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: stale route; no upstream MainThread method matches"
				));

				continue;
			}

			let Some((_, Method, Fact)) = Upstream.get(Key) else {
				continue;
			};

			if !Is_Event_Like(Method, Fact) {
				Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: Refresh route is only valid for Event=true or $emit* rows"
				));
			}

			if Str(Route, "Reason").is_empty() {
				Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: route needs a Reason"
				));
			}

			Validate_Refresh_Route(Key, Route, &mut Errors);
		}
	}

	if let Some(Contracts) = Raw_Method_Contracts {
		let mut Bare_Methods:BTreeSet<String> = BTreeSet::new();

		for (_, Method, _) in Upstream.values() {
			Bare_Methods.insert(Bare_Method(Method).to_string());
		}

		for (Name, Contract) in Contracts {
			if !Bare_Methods.contains(Name) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
				));

				continue;
			}

			let Reason = Str(Contract, "Reason");

			if Reason.is_empty() {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: contract needs a Reason"
				));
			}

			let Owner =
				Contract.get("Owner").and_then(Value::as_str).unwrap_or("");

			if !IsOwner(Owner) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: Owner must be StockRenderer, Mountain or Split"
				));
			}

			let RawRelay = Contract
				.get("RawRelay")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let MountainForward = Contract
				.get("MountainForward")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let SideEffect = Contract
				.get("SideEffect")
				.and_then(Value::as_str)
				.unwrap_or("None");

			let RequiresReplyRouting = Contract
				.get("RequiresReplyRouting")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			if !Is_Valid_Side_Effect(SideEffect) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: invalid SideEffect {SideEffect}"
				));
			}

			if RawRelay
				&& MountainForward
				&& !RequiresReplyRouting
				&& SideEffect != "NonOverlapping"
			{
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: raw relay and Mountain forwarding both true without RequiresReplyRouting or explicit NonOverlapping side-effect contract"
				));
			}

			if Owner == "Split"
				&& !(RawRelay
					&& MountainForward
					&& SideEffect == "NonOverlapping")

			{
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
				));
			}
		}
	}

	let StockCustomers = InferStockCustomers(LandRoot, &Upstream)?;

	// --- payload mappings ------------------------------------------------
	let PayloadPolicy = Policy.get("PayloadShapes").and_then(Value::as_object);

	let mut PayloadByKey:BTreeMap<String, Value> = BTreeMap::new();

	let mut PayloadByMethod:BTreeMap<String, Value> = BTreeMap::new();

	let mut LegacyPayloadByMethod:BTreeMap<String, Value> = BTreeMap::new();

	if let Some(Rows) = PayloadPolicy {
		for (Key, Mapping) in Rows {
			if Mapping.get("Legacy").and_then(Value::as_bool) == Some(true) {
				let AliasOf = Str(Mapping, "AliasOf");

				let Some((_, Method, Fact)) = Upstream.get(&AliasOf) else {
					Errors.push(format!(
						"PayloadShapes.{Key}: Legacy payload mapping needs AliasOf naming an upstream key, got {AliasOf}"
					));

					continue;
				};

				let MethodKey =
					Key.rsplit('/').next().unwrap_or(Key).to_string();

				if PayloadByMethod.contains_key(&MethodKey)

					|| LegacyPayloadByMethod.contains_key(&MethodKey)

				{
					Errors.push(format!(
						"PayloadShapes.{Key}: duplicate payload mapping for method {MethodKey}"
					));

					continue;
				}

				if let Some(Clean) =
					ValidatePayload(Key, Mapping, &Params(Fact), &mut Errors)

				{
					LegacyPayloadByMethod
						.insert(MethodKey.clone(), Clean.clone());

					PayloadByMethod.insert(MethodKey, Clean);
				}

				continue;
			}

			let Targets:Vec<String> = if Key.contains('/') {
				if Upstream.contains_key(Key) {
					vec![Key.clone()]
				} else {
					Vec::new()
				}
			} else {
				Upstream
					.keys()
					.filter(|Candidate| Candidate.ends_with(&format!("/{Key}")))
					.cloned()
					.collect()
			};

			if Targets.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: no upstream MainThread method matches; mark legacy aliases with Legacy:true and AliasOf"
				));

				continue;
			}

			if Targets.len() > 1 {
				Errors.push(format!(
					"PayloadShapes.{Key}: ambiguous bare method matches {}; use a shape-qualified key",

					Targets.join(", ")
				));

				continue;
			}

			let TargetKey = &Targets[0];

			let Some((_, MethodKey, Fact)) = Upstream.get(TargetKey) else {
				continue;
			};

			let Some(Clean) =
				ValidatePayload(Key, Mapping, &Params(Fact), &mut Errors)

			else {
				continue;
			};

			if PayloadByKey.contains_key(TargetKey) {
				Errors.push(format!(
					"PayloadShapes.{Key}: duplicate mapping for {TargetKey}"
				));

				continue;
			}

			if let Some(Previous) = PayloadByMethod.get(MethodKey) {
				if Previous != &Clean {
					Errors.push(format!(
						"PayloadShapes.{Key}: method {MethodKey} has conflicting payload mappings across shapes; shape-aware wiring is required"
					));

					continue;
				}
			}

			if LegacyPayloadByMethod.contains_key(MethodKey) {
				Errors.push(format!(
					"PayloadShapes.{Key}: method {MethodKey} collides with a legacy payload mapping"
				));

				continue;
			}

			PayloadByKey.insert(TargetKey.clone(), Clean.clone());

			PayloadByMethod.insert(MethodKey.clone(), Clean);
		}
	}

	// --- rows ------------------------------------------------------------
	let mut Rows:BTreeMap<String, Value> = BTreeMap::new();

	let mut ParameterShapes:BTreeMap<String, Value> = BTreeMap::new();

	let mut Derived_Rows:Vec<Store::Derived::Row::Type> = Vec::new();

	for (Key, (Shape, Method, Fact)) in &Upstream {
		let Customer = StockCustomers.get(Shape).and_then(|Customers| {
			Customers.iter().find(|Customer| Customer.Methods.contains(Method))
		});

		let ReturnType = Fact.Return.as_str();

		let Exception = Ownership_Exceptions.and_then(|Rows| Rows.get(Key));

		let Override_Owner =
			Exception.and_then(|Row| Row.get("Owner")).and_then(Value::as_str);

		let Owner = match Override_Owner {
			Some(Owner) => Owner.to_string(),

			None if Customer.is_some() => "StockRenderer".to_string(),

			None => "Mountain".to_string(),
		};

		if Override_Owner == Some("StockRenderer") && Customer.is_none() {
			Errors.push(format!(
				"ownership for {Key}: StockRenderer exception requires a stock MainThread customer under {}",

				Constants::StockRoot
			));
		}

		if !IsOwner(&Owner) {
			Errors.push(format!(
				"ownership for {Key}: derived invalid owner {Owner} (stock-customer inference failed)"
			));

			continue;
		}

		let Event_Like = Is_Event_Like(Method, Fact);

		let SideEffect = Exception
			.and_then(|Row| Row.get("SideEffect"))
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| Side_Effect_Of(Method, Fact, &Owner));

		let ReturnVoid = Fact.ReturnVoid || ReturnType == "void";

		let Returns_Value = ReturnType != "void";

		let StockReply = if Owner == "StockRenderer" && Returns_Value {
			"AwaitRenderer".to_string()
		} else {
			"None".to_string()
		};

		let MountainReply = if Owner == "Mountain" || Owner == "Split" {
			"RelayResult".to_string()
		} else {
			"None".to_string()
		};

		let RawRelay = Owner != "Mountain";

		let MountainForward = Owner == "Mountain" || Owner == "Split";

		let RequiresReplyRouting = StockReply == "AwaitRenderer"
			|| (MountainReply == "RelayResult" && Returns_Value);

		let Refresh =
			Refresh_Routes.and_then(|Routes| Routes.get(Key)).map(|Route| {
				json!({
					"Feature": Str(Route, "Feature"),
					"MountainEffect": Str(Route, "MountainEffect"),
					"SkyChannel": Str(Route, "SkyChannel"),
				})
			});

		if Refresh.is_some() && !Event_Like {
			Errors.push(format!(
				"ownership for {Key}: Refresh route requires an Event=true or $emit* method"
			));
		}

		let EventForwarding =
			Event_Forwarding_Of(Event_Like, &Owner, Refresh.is_some());

		let Register = Fact.Register;

		let ProviderIdOwner = if Register {
			if let Some(Provider) =
				Exception.and_then(|Row| Row.get("ProviderIdOwner"))

			{
				if Provider.is_null() { None } else { Some(Provider.clone()) }
			} else if Owner == "Split" {
				Errors.push(format!(
					"ownership for {Key}: Split registration requires an authored ProviderIdOwner exception"
				));

				None
			} else {
				Some(json!({
					"Key": Key,
					"MintedBy": if Owner == "Mountain" { "Mountain" } else { "Stock" },
					"Namespace": Object_Key(Shape),
				}))
			}
		} else {
			None
		};

		let ObjectKey = Exception
			.and_then(|Row| Row.get("ObjectKey"))
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| Object_Key(Shape));

		let Guard = Exception
			.and_then(|Row| Row.get("Guard"))
			.cloned()
			.unwrap_or_else(|| Guard_Of(&Owner));

		let Origin = Exception
			.and_then(|Row| Row.get("Origin"))
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| "ExtHost".to_string());

		let Reason = if let Some(Exception) = Exception {
			let Text = Str(Exception, "Reason");

			if Text.is_empty() {
				Errors.push(format!(
					"ownership for {Key}: exception Reason must be non-empty"
				));
			}

			Text
		} else if let Some(Customer) = Customer {
			if !Returns_Value {
				format!(
					"stock customer {}#{} implements {Method} with synchronous void return; stock renderer owns the method; no Mountain forwarding",

					Customer.File, Customer.Class
				)
			} else {
				format!(
					"stock customer {}#{} implements {Method} returning {ReturnType}; stock renderer owns the method; renderer-reply-only wait required (StockReply=AwaitRenderer), no Mountain forwarding",

					Customer.File, Customer.Class
				)
			}
		} else {
			format!(
				"no stock MainThread customer under {} implements {Shape}; Mountain owns the method{}",

				Constants::StockRoot,

				if RequiresReplyRouting {
					"; reply routing required (MountainReply=RelayResult)"
				} else {
					""
				}
			)
		};

		if Reason.is_empty() {
			Errors.push(format!("ownership for {Key}: missing Reason"));
		}

		let Parameters = Params(Fact);

		let Payload = PayloadByKey
			.get(Key)
			.cloned()
			.or_else(|| PayloadByMethod.get(Method).cloned())
			.unwrap_or_else(|| json!({ "Kind": "Positional" }));

		if let Some(Previous) = PayloadByMethod.get(Method) {
			if Previous != &Payload {
				Errors.push(format!(
					"payload mapping for {Key}: method {Method} conflicts with another shape's payload mapping"
				));
			}
		} else {
			PayloadByMethod.insert(Method.clone(), Payload.clone());
		}

		ParameterShapes.insert(Key.clone(), json!(Parameters));

		let Wire = MethodTable.get(Key).cloned().unwrap_or_default();

		let Row = json!({
			"Event": Fact.Event,
			"EventForwarding": EventForwarding,
			"Guard": Guard,
			"Method": Method,
			"MountainForward": MountainForward,
			"MountainReply": MountainReply,
			"ObjectKey": ObjectKey,
			"Origin": Origin,
			"Owner": &Owner,
			"Parameters": Parameters,
			"Payload": Payload,
			"ProviderIdOwner": ProviderIdOwner,
			"RawRelay": RawRelay,
			"Reason": &Reason,
			"Refresh": Refresh,
			"Register": Register,
			"RequiresReplyRouting": RequiresReplyRouting,
			"ReturnType": Fact.Return.clone(),
			"ReturnVoid": ReturnVoid,
			"Shape": Shape,
			"SideEffect": SideEffect,
			"StockReply": StockReply,
			"TypeNames": json!(Fact.ParamTypes.clone()),
			"Wire": Wire,
		});

		Validate_Contract(Key, &Row, &mut Errors);

		Derived_Rows.push(Derived_Row(
			Key,

			Shape,

			Method,

			Fact,

			&Wire,

			&Owner,

			&Reason,

			&Parameters,

			&Payload,

			&Row,

			Source_Digest,
		));

		Rows.insert(Key.clone(), Row);
	}

	// --- explicit raw-method contracts (shape-less raw ext-host lookup) ---
	let mut Raw_Method_Rows:BTreeMap<String, Vec<&Value>> = BTreeMap::new();

	for Row in Rows.values() {
		let Name = Bare_Method(&Str(Row, "Method")).to_string();

		Raw_Method_Rows.entry(Name).or_default().push(Row);
	}

	if let Some(Contracts) = Raw_Method_Contracts {
		for Name in Contracts.keys() {
			if !Raw_Method_Rows.contains_key(Name) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
				));
			}
		}
	}

	let mut Raw_Method_Table:BTreeMap<String, Value> = BTreeMap::new();

	for (Name, Method_Rows) in &Raw_Method_Rows {
		let Owners:BTreeSet<String> =
			Method_Rows.iter().map(|Row| Str(Row, "Owner")).collect();

		let Shapes:BTreeSet<String> =
			Method_Rows.iter().map(|Row| Str(Row, "Shape")).collect();

		let Ambiguous = Method_Rows.len() > 1;

		let Policy_Row = Raw_Method_Contracts.and_then(|Rows| Rows.get(Name));

		let (
			Owner,

			RawRelay,

			MountainForward,

			StockReply,

			MountainReply,

			RequiresReplyRouting,

			EventForwarding,

			SideEffect,

			Guard,

			Origin,

			Reason,
		) = if let Some(Policy_Row) = Policy_Row {
			let Owner = Str(Policy_Row, "Owner");

			let RawRelay = Policy_Row
				.get("RawRelay")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let MountainForward = Policy_Row
				.get("MountainForward")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let StockReply = Policy_Row
				.get("StockReply")
				.and_then(Value::as_str)
				.unwrap_or("None")
				.to_string();

			let MountainReply = Policy_Row
				.get("MountainReply")
				.and_then(Value::as_str)
				.unwrap_or("None")
				.to_string();

			let RequiresReplyRouting = Policy_Row
				.get("RequiresReplyRouting")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let EventForwarding = Policy_Row
				.get("EventForwarding")
				.and_then(Value::as_str)
				.unwrap_or("None")
				.to_string();

			let SideEffect = Policy_Row
				.get("SideEffect")
				.and_then(Value::as_str)
				.unwrap_or("None")
				.to_string();

			let Guard = Policy_Row.get("Guard").cloned().unwrap_or(Value::Null);

			let Origin = Policy_Row
				.get("Origin")
				.and_then(Value::as_str)
				.unwrap_or("ExtHost")
				.to_string();

			let Reason = Str(Policy_Row, "Reason");

			if Owners.len() > 1 && Owner != "Split" {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: rows across shapes disagree on Owner; an explicit Split NonOverlapping raw contract is required"
				));
			}

			if !Is_Valid_Side_Effect(&SideEffect) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: invalid SideEffect {SideEffect}"
				));
			}

			if !Is_Valid_Event_Forwarding(&EventForwarding) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: invalid EventForwarding {EventForwarding}"
				));
			}

			if !Is_Valid_Origin(&Origin) {
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: invalid Origin {Origin}"
				));
			}

			if RawRelay
				&& MountainForward
				&& !RequiresReplyRouting
				&& SideEffect != "NonOverlapping"
			{
				Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: raw relay and Mountain forwarding both true without RequiresReplyRouting or explicit NonOverlapping side-effect contract"
				));
			}

			(
				Owner,

				RawRelay,

				MountainForward,

				StockReply,

				MountainReply,

				RequiresReplyRouting,

				EventForwarding,

				SideEffect,

				Guard,

				Origin,

				Reason,
			)
		} else {
			if Owners.len() > 1 {
				Errors.push(format!(
					"raw method contract for {Name}: rows across shapes disagree on Owner ({}); add an explicit Ownership.RawMethodContracts.{Name} exception",

					Owners.iter().cloned().collect::<Vec<String>>().join(", ")
				));

				continue;
			}

			let Owner = Owners.iter().next().cloned().unwrap_or_default();

			let RawRelay = Method_Rows.iter().any(|Row| {
				Row.get("RawRelay").and_then(Value::as_bool).unwrap_or(false)
			});

			let MountainForward = Method_Rows.iter().any(|Row| {
				Row.get("MountainForward")
					.and_then(Value::as_bool)
					.unwrap_or(false)
			});

			let StockReply = if Method_Rows
				.iter()
				.any(|Row| Str(Row, "StockReply") == "AwaitRenderer")

			{
				"AwaitRenderer".to_string()
			} else {
				"None".to_string()
			};

			let MountainReply = if Method_Rows
				.iter()
				.any(|Row| Str(Row, "MountainReply") == "RelayResult")

			{
				"RelayResult".to_string()
			} else {
				"None".to_string()
			};

			let RequiresReplyRouting = Method_Rows.iter().any(|Row| {
				Row.get("RequiresReplyRouting")
					.and_then(Value::as_bool)
					.unwrap_or(false)
			});

			let Event_Set:BTreeSet<String> = Method_Rows
				.iter()
				.map(|Row| Str(Row, "EventForwarding"))
				.filter(|Each| Each != "None")
				.collect();

			let EventForwarding = if Event_Set.is_empty() {
				"None".to_string()
			} else if Event_Set.len() == 1 {
				Event_Set.iter().next().cloned().unwrap_or_default()
			} else if Event_Set.contains("RefreshRoute") {
				"RefreshRoute".to_string()
			} else if Event_Set.contains("MountainAndSky") {
				"MountainAndSky".to_string()
			} else {
				"RawOnly".to_string()
			};

			let Side_Set:BTreeSet<String> =
				Method_Rows.iter().map(|Row| Str(Row, "SideEffect")).collect();

			if Side_Set.len() > 1 {
				Errors.push(format!(
					"raw method contract for {Name}: rows across shapes disagree on SideEffect ({}); add an explicit Ownership.RawMethodContracts.{Name} exception",

					Side_Set.iter().cloned().collect::<Vec<String>>().join(", ")
				));

				continue;
			}

			let SideEffect = Side_Set
				.iter()
				.next()
				.cloned()
				.unwrap_or_else(|| "None".to_string());

			let Guard = Guard_Of(&Owner);

			let Origin = "ExtHost".to_string();

			let Reason = if Method_Rows.len() == 1 {
				Str(Method_Rows[0], "Reason")
			} else {
				format!(
					"raw method {Name} shared by {} upstream shape(s) with uniform owner {Owner}; union contract RawRelay={RawRelay} MountainForward={MountainForward} RequiresReplyRouting={RequiresReplyRouting}",

					Shapes.len()
				)
			};

			(
				Owner,

				RawRelay,

				MountainForward,

				StockReply,

				MountainReply,

				RequiresReplyRouting,

				EventForwarding,

				SideEffect,

				Guard,

				Origin,

				Reason,
			)
		};

		if RawRelay
			&& MountainForward
			&& !RequiresReplyRouting
			&& SideEffect != "NonOverlapping"
		{
			Errors.push(format!(
				"raw method contract for {Name}: RawRelay and MountainForward both true without RequiresReplyRouting or an explicit NonOverlapping side-effect contract"
			));
		}

		Raw_Method_Table.insert(
			Name.clone(),

			json!({
				"Ambiguous": Ambiguous,
				"EventForwarding": EventForwarding,
				"Guard": Guard,
				"MountainForward": MountainForward,
				"MountainReply": MountainReply,
				"Origin": Origin,
				"Owner": Owner,
				"RawRelay": RawRelay,
				"Reason": Reason,
				"RequiresReplyRouting": RequiresReplyRouting,
				"Shapes": Shapes.iter().cloned().collect::<Vec<String>>(),
				"SideEffect": SideEffect,
				"StockReply": StockReply,
			}),
		);
	}

	// --- object coherence and provider namespace uniqueness --------------
	let mut Object_Owners:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for Row in Rows.values() {
		let ObjectKey = Str(Row, "ObjectKey");

		Object_Owners.entry(ObjectKey).or_default().insert(Str(Row, "Owner"));
	}

	for (ObjectKey, Owners) in &Object_Owners {
		if Owners.len() > 1 {
			Errors.push(format!(
				"object coherence for {ObjectKey}: methods resolve to multiple owners ({}); declare an explicit Ownership exception with a documented state/effect split",

				Owners.iter().cloned().collect::<Vec<String>>().join(", ")
			));
		}
	}

	let mut Namespace_Minters:BTreeMap<String, BTreeSet<String>> =
		BTreeMap::new();

	for Row in Rows.values() {
		if let Some(Provider) = Row.get("ProviderIdOwner") {
			if !Provider.is_null() {
				Namespace_Minters
					.entry(Str(Provider, "Namespace"))
					.or_default()
					.insert(Str(Provider, "MintedBy"));
			}
		}
	}

	for (Namespace, Minters) in &Namespace_Minters {
		if Minters.len() > 1 {
			Errors.push(format!(
				"provider id owner for {Namespace}: multiple minting owners ({}); one provider family must have exactly one id owner",

				Minters.iter().cloned().collect::<Vec<String>>().join(", ")
			));
		}
	}

	if !Errors.is_empty() {
		return Err(format!(
			"MainThread protocol derivation failed with {} error(s):\n- {}",

			Errors.len(),

			Errors.join("\n- ")
		));
	}

	let LegacyWireTable:Map<String, Value> = LegacyWireRows
		.map(|Rows| {
			Rows.iter()
				.map(|(Key, Row)| (Key.clone(), json!(Str(Row, "Wire"))))
				.collect()
		})
		.unwrap_or_default();

	let mut StockCount = 0usize;

	let mut MountainCount = 0usize;

	let mut SplitCount = 0usize;

	let mut AwaitRendererCount = 0usize;

	let mut ReplyRoutingCount = 0usize;

	for Row in Rows.values() {
		match Row.get("Owner").and_then(Value::as_str) {
			Some("StockRenderer") => StockCount += 1,

			Some("Mountain") => MountainCount += 1,

			Some("Split") => SplitCount += 1,

			_ => {},
		}

		if Str(Row, "StockReply") == "AwaitRenderer" {
			AwaitRendererCount += 1;
		}

		if Row.get("RequiresReplyRouting").and_then(Value::as_bool)

			== Some(true)

		{
			ReplyRoutingCount += 1;
		}
	}

	let Ambiguous_Raw_Count = Raw_Method_Table
		.values()
		.filter(|Row| {
			Row.get("Ambiguous").and_then(Value::as_bool) == Some(true)
		})
		.count();

	let Authored_Ownership_Count =
		Ownership_Exceptions.map(|Rows| Rows.len()).unwrap_or(0)

			+ Refresh_Routes.map(|Rows| Rows.len()).unwrap_or(0)

			+ Raw_Method_Contracts.map(|Rows| Rows.len()).unwrap_or(0);

	let Provenance = json!({
		"AmbiguousRawMethodCount": Ambiguous_Raw_Count,
		"AuthoredOwnershipExceptionCount": Authored_Ownership_Count,
		"AwaitRendererReplyCount": AwaitRendererCount,
		"ContractSchema": "Land.MainThreadOwnershipContract/1",
		"DriftPayloadRowCount": PayloadPolicy.map(|Rows| Rows.values().filter(|Row| Row.get("AllowOutOfRangeArguments").and_then(Value::as_bool) == Some(true)).count()).unwrap_or(0),
		"ExplicitSplitRowCount": SplitCount,
		"FactsPath": Constants::Facts,
		"LegacyWireRowCount": LegacyWireTable.len(),
		"MethodCount": Upstream.len(),
		"MountainOwnedRowCount": MountainCount,
		"PayloadRowCount": PayloadByMethod.len(),
		"PolicyPath": Constants::Policy,
		"RawMethodContractCount": Raw_Method_Table.len(),
		"RefreshRouteCount": Refresh_Routes.map(|Rows| Rows.len()).unwrap_or(0),
		"ReplyRoutingRequiredCount": ReplyRoutingCount,
		"Schema": "Land.MainThreadProtocolTable/1",
		"ShapeCount": Upstream.values().map(|(Shape, _, _)| Shape.clone()).collect::<BTreeSet<String>>().len(),
		"StockOnlyRowCount": StockCount,
	});

	let ProvenanceLine = format!(
		"export const MainThreadProtocolProvenance: MainThreadProtocolProvenance = {};",

		Json(&Provenance)
	);

	let RowsLine = format!(
		"export const MainThreadMethodRows: Readonly<Record<string, MainThreadMethodRow>> = {};",

		Json(&Value::Object(
			Rows.iter()
				.map(|(Key, Value)| (Key.clone(), Value.clone()))
				.collect()
		))
	);

	let RawContractsLine = format!(
		"export const MainThreadRawMethodContracts: Readonly<Record<string, MainThreadRawMethodContract>> = {};",

		Json(&Value::Object(
			Raw_Method_Table
				.iter()
				.map(|(Key, Value)| (Key.clone(), Value.clone()))
				.collect()
		))
	);

	let MethodTableLine = format!(
		"export const MainThreadMethodTable: Readonly<Record<string, string>> = {};",

		Json(&Value::Object(
			MethodTable
				.into_iter()
				.map(|(Key, Wire)| (Key, json!(Wire)))
				.collect()
		))
	);

	let ParameterShapesLine = format!(
		"export const MainThreadParameterShapes: Readonly<Record<string, readonly MainThreadParameterShape[]>> = {};",

		Json(&Value::Object(ParameterShapes.into_iter().collect()))
	);

	let PayloadLine = format!(
		"export const MainThreadPayloadByMethod: Readonly<Record<string, MainThreadPayloadMapping>> = {};",

		Json(&Value::Object(PayloadByMethod.into_iter().collect()))
	);

	let LegacyLine = format!(
		"export const MainThreadLegacyWireRows: Readonly<Record<string, string>> = {};",

		Json(&Value::Object(LegacyWireTable))
	);

	let SCMLine = format!(
		"export const MainThreadSCMSurfaces: readonly string[] = {};",

		Json(&Value::Array(
			SCMSurfaces.into_iter().map(Value::String).collect()
		))
	);

	let AmbiguousLine = format!(
		"export const MainThreadAmbiguousNames: readonly string[] = {};",

		Json(&Value::Array(
			AmbiguousNames.into_iter().map(Value::String).collect()
		))
	);

	let OwnershipCounts = format!(
		"// Ownership counts: StockRenderer={StockCount} Mountain={MountainCount} Split={SplitCount} AwaitRenderer={AwaitRendererCount} ReplyRoutingRequired={ReplyRoutingCount} AuthoredOwnershipExceptions={Authored_Ownership_Count}"
	);

	let Header = [
		"// Run: Maintain Codegen MainThreadProtocol",

		"// Check: Maintain Codegen MainThreadProtocol --Check",

		"//",

		"// Source facts: Target/Knowledge.redb#Upstream.VSCodeProtocol (parsed extHost.protocol.ts)",

		"// Ownership contract derived from stock MainThread customers under Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts plus explicit authored Ownership exceptions (no catch-all Split)",

		"// Authored policy: Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json (wire, payload and minimal non-inferable ownership exceptions)",

		OwnershipCounts.as_str(),

		"//",

		"// Every upstream MainThread*Shape method has one row here: wire name, explicit ownership",

		"// contract, parameter shape and declarative payload mapping. Do not add hand",

		"// rows to this file; edit the authored policy and regenerate.",

		"",

		"export type MainThreadOwner = \"StockRenderer\" | \"Mountain\" | \"Split\";",

		"",

		"export type MainThreadStockReply = \"None\" | \"AwaitRenderer\";",

		"",

		"export type MainThreadMountainReply = \"None\" | \"RelayResult\";",

		"",

		"export type MainThreadEventForwarding = \"None\" | \"RawOnly\" | \"MountainAndSky\" | \"RefreshRoute\";",

		"",

		"export type MainThreadSideEffect = \"None\" | \"StockOnly\" | \"MountainOnly\" | \"NonOverlapping\";",

		"",

		"export type MainThreadOrigin = \"ExtHost\" | \"MountainNative\" | \"Wind\" | \"Test\" | \"Native\" | \"Any\";",

		"",

		"export interface MainThreadRefreshRoute {",

		"\treadonly Feature: string;",

		"\treadonly SkyChannel: string;",

		"\treadonly MountainEffect: string;",

		"}",

		"",

		"export interface MainThreadProviderIdOwner {",

		"\treadonly Namespace: string;",

		"\treadonly MintedBy: \"Stock\" | \"Mountain\" | \"Sky\";",

		"\treadonly Key: string;",

		"}",

		"",

		"export interface MainThreadGuard {",

		"\treadonly Condition: \"NativeExtensionHostRPC\" | \"OriginExtHost\";",

		"\treadonly YieldTo: \"Stock\" | \"Mountain\";",

		"}",

		"",

		"export interface MainThreadParameterShape {",

		"\treadonly Name: string;",

		"\treadonly Type: string;",

		"\treadonly Optional: boolean;",

		"\treadonly Rest: boolean;",

		"}",

		"",

		"export type MainThreadPayloadMapping =",

		"\t| { readonly Kind: \"Positional\" }",

		"\t| { readonly Kind: \"Object\"; readonly Fields: Readonly<Record<string, number>> }",

		"\t| { readonly Kind: \"ShowTextDocument\" }",

		"\t| { readonly Kind: \"ChatBuffers\"; readonly ArgumentIndex: number };",

		"",

		"export interface MainThreadMethodRow {",

		"\treadonly Shape: string;",

		"\treadonly Method: string;",

		"\treadonly Wire: string;",

		"\treadonly Owner: MainThreadOwner;",

		"\treadonly Reason: string;",

		"\treadonly Parameters: readonly MainThreadParameterShape[];",

		"\treadonly TypeNames: readonly string[];",

		"\treadonly ReturnType: string;",

		"\treadonly ReturnVoid: boolean;",

		"\treadonly Event: boolean;",

		"\treadonly Register: boolean;",

		"\treadonly Payload: MainThreadPayloadMapping;",

		"\treadonly RawRelay: boolean;",

		"\treadonly MountainForward: boolean;",

		"\treadonly StockReply: MainThreadStockReply;",

		"\treadonly MountainReply: MainThreadMountainReply;",

		"\treadonly RequiresReplyRouting: boolean;",

		"\treadonly EventForwarding: MainThreadEventForwarding;",

		"\treadonly Refresh: MainThreadRefreshRoute | null;",

		"\treadonly SideEffect: MainThreadSideEffect;",

		"\treadonly ProviderIdOwner: MainThreadProviderIdOwner | null;",

		"\treadonly ObjectKey: string;",

		"\treadonly Guard: MainThreadGuard | null;",

		"\treadonly Origin: MainThreadOrigin;",

		"}",

		"",

		"export interface MainThreadRawMethodContract {",

		"\treadonly Owner: MainThreadOwner;",

		"\treadonly Shapes: readonly string[];",

		"\treadonly Ambiguous: boolean;",

		"\treadonly RawRelay: boolean;",

		"\treadonly MountainForward: boolean;",

		"\treadonly StockReply: MainThreadStockReply;",

		"\treadonly MountainReply: MainThreadMountainReply;",

		"\treadonly RequiresReplyRouting: boolean;",

		"\treadonly EventForwarding: MainThreadEventForwarding;",

		"\treadonly SideEffect: MainThreadSideEffect;",

		"\treadonly Guard: MainThreadGuard | null;",

		"\treadonly Origin: MainThreadOrigin;",

		"\treadonly Reason: string;",

		"}",

		"",

		"export interface MainThreadProtocolProvenance {",

		"\treadonly Schema: string;",

		"\treadonly ContractSchema: string;",

		"\treadonly FactsPath: string;",

		"\treadonly PolicyPath: string;",

		"\treadonly ShapeCount: number;",

		"\treadonly MethodCount: number;",

		"\treadonly LegacyWireRowCount: number;",

		"\treadonly PayloadRowCount: number;",

		"\treadonly DriftPayloadRowCount: number;",

		"\treadonly StockOnlyRowCount: number;",

		"\treadonly MountainOwnedRowCount: number;",

		"\treadonly ExplicitSplitRowCount: number;",

		"\treadonly AwaitRendererReplyCount: number;",

		"\treadonly ReplyRoutingRequiredCount: number;",

		"\treadonly AuthoredOwnershipExceptionCount: number;",

		"\treadonly RefreshRouteCount: number;",

		"\treadonly RawMethodContractCount: number;",

		"\treadonly AmbiguousRawMethodCount: number;",

		"}",

		"",

		ProvenanceLine.as_str(),

		"",

		RowsLine.as_str(),

		"",

		RawContractsLine.as_str(),

		"",

		MethodTableLine.as_str(),

		"",

		ParameterShapesLine.as_str(),

		"",

		PayloadLine.as_str(),

		"",

		LegacyLine.as_str(),

		"",

		SCMLine.as_str(),

		"",

		AmbiguousLine.as_str(),

		"",
	];

	Ok((Header.join("\n"), Derived_Rows))
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {

	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Parameter_Text(Name:&str, Type:&str, Optional:bool, Rest:bool) -> String {

	let mut Text = String::new();

	if Rest {
		Text.push_str("...");
	}

	Text.push_str(Name);

	Text.push(':');

	Text.push_str(Type);

	if Optional {
		Text.push('?');
	}

	Text
}

fn Is_Async(ReturnType:&str, ReturnOptionalThenable:bool) -> bool {

	ReturnOptionalThenable
		|| ReturnType.starts_with("Promise")

		|| ReturnType.starts_with("Thenable")
}

fn Payload_Text(Payload:&Value) -> String {

	let Kind = Str(Payload, "Kind");

	match Kind.as_str() {
		"Object" => {
			let mut Entries:Vec<String> = Payload
				.get("Fields")
				.and_then(Value::as_object)
				.map(|Fields| {
					Fields
						.iter()
						.map(|(Field, Index)| {
							format!(
								"{Field}={}",

								Index.as_u64().unwrap_or(u64::MAX)
							)
						})
						.collect()
				})
				.unwrap_or_default();

			Entries.sort();

			format!("Object:{}", Entries.join(","))
		},

		"ChatBuffers" => {
			format!(
				"ChatBuffers:{}",

				Payload
					.get("ArgumentIndex")
					.and_then(Value::as_u64)
					.unwrap_or(u64::MAX)
			)
		},

		Other => Other.to_string(),
	}
}

/// Build one typed `Derived::MainThreadProtocol` row for a derived method.
pub fn Derived_Row(
	Key:&str,

	Shape:&str,

	Method:&str,

	Fact:&Store::Upstream::VSCodeProtocolMethod::Type,

	Wire:&str,

	Owner:&str,

	Reason:&str,

	Parameters:&[Value],

	Payload:&Value,

	Contract:&Value,

	Source_Digest:&str,
) -> Store::Derived::Row::Type {

	let ParameterShape:Vec<String> = Parameters
		.iter()
		.map(|Parameter| {
			Parameter_Text(
				&Str(Parameter, "Name"),

				&Str(Parameter, "Type"),

				Parameter
					.get("Optional")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				Parameter.get("Rest").and_then(Value::as_bool).unwrap_or(false),
			)
		})
		.collect();

	let ReturnType = Fact.Return.as_str();

	let ReturnOptionalThenable = Fact.ReturnOptionalThenable;

	let Channel = Fact.Channel.as_str();

	let Channels = if Channel.is_empty() {
		vec![Shape.to_string()]
	} else {
		vec![Channel.to_string()]
	};

	let Values = vec![
		Column(
			"Direction",

			Store::Derived::Value::Enum::Text(Constants::Direction.to_string()),
		),

		Column("Request", Store::Derived::Value::Enum::Text(Wire.to_string())),

		Column(
			"Response",

			Store::Derived::Value::Enum::Text(ReturnType.to_string()),
		),

		Column(
			"ParameterShape",

			Store::Derived::Value::Enum::TextList(ParameterShape),
		),

		Column("Owner", Store::Derived::Value::Enum::Text(Owner.to_string())),

		Column("Policy", Store::Derived::Value::Enum::Text(Reason.to_string())),

		Column(
			"Async",

			Store::Derived::Value::Enum::Flag(Is_Async(
				ReturnType,

				ReturnOptionalThenable,
			)),
		),

		Column("Channels", Store::Derived::Value::Enum::TextList(Channels)),

		Column("Shape", Store::Derived::Value::Enum::Text(Shape.to_string())),

		Column("Method", Store::Derived::Value::Enum::Text(Method.to_string())),

		Column("Wire", Store::Derived::Value::Enum::Text(Wire.to_string())),

		Column(
			"TypeNames",

			Store::Derived::Value::Enum::TextList(Fact.ParamTypes.clone()),
		),

		Column(
			"ReturnVoid",

			Store::Derived::Value::Enum::Flag(Fact.ReturnVoid),
		),

		Column("Event", Store::Derived::Value::Enum::Flag(Fact.Event)),

		Column("Register", Store::Derived::Value::Enum::Flag(Fact.Register)),

		Column(
			"Payload",

			Store::Derived::Value::Enum::Text(Payload_Text(Payload)),
		),

		Column(
			"RawRelay",

			Store::Derived::Value::Enum::Flag(
				Contract
					.get("RawRelay")
					.and_then(Value::as_bool)
					.unwrap_or(false),
			),
		),

		Column(
			"MountainForward",

			Store::Derived::Value::Enum::Flag(
				Contract
					.get("MountainForward")
					.and_then(Value::as_bool)
					.unwrap_or(false),
			),
		),

		Column(
			"StockReply",

			Store::Derived::Value::Enum::Text(Str(Contract, "StockReply")),
		),

		Column(
			"MountainReply",

			Store::Derived::Value::Enum::Text(Str(Contract, "MountainReply")),
		),

		Column(
			"RequiresReplyRouting",

			Store::Derived::Value::Enum::Flag(
				Contract
					.get("RequiresReplyRouting")
					.and_then(Value::as_bool)
					.unwrap_or(false),
			),
		),

		Column(
			"EventForwarding",

			Store::Derived::Value::Enum::Text(Str(Contract, "EventForwarding")),
		),

		Column(
			"Refresh",

			Store::Derived::Value::Enum::Text(Refresh_Text(
				Contract.get("Refresh"),
			)),
		),

		Column(
			"SideEffect",

			Store::Derived::Value::Enum::Text(Str(Contract, "SideEffect")),
		),

		Column(
			"ProviderIdOwner",

			Store::Derived::Value::Enum::Text(Provider_Text(
				Contract.get("ProviderIdOwner"),
			)),
		),

		Column(
			"ObjectKey",

			Store::Derived::Value::Enum::Text(Str(Contract, "ObjectKey")),
		),

		Column(
			"Guard",

			Store::Derived::Value::Enum::Text(Guard_Text(
				Contract.get("Guard"),
			)),
		),

		Column(
			"Origin",

			Store::Derived::Value::Enum::Text(Str(Contract, "Origin")),
		),
	];

	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::MainThreadProtocol,

		Key:Key.to_string(),

		Values,

		Provenance:Constants::Provenance.to_string(),

		Source_Digest:Source_Digest.to_string(),
	}
}

fn Refresh_Text(Refresh:Option<&Value>) -> String {

	match Refresh {
		Some(Route) if !Route.is_null() => {
			format!(
				"{}|{}|{}",

				Str(Route, "Feature"),

				Str(Route, "SkyChannel"),

				Str(Route, "MountainEffect"),
			)
		},

		_ => String::new(),
	}
}

fn Provider_Text(Provider:Option<&Value>) -> String {

	match Provider {
		Some(Provider) if !Provider.is_null() => {
			format!(
				"{}|{}|{}",

				Str(Provider, "Namespace"),

				Str(Provider, "MintedBy"),

				Str(Provider, "Key"),
			)
		},

		_ => String::new(),
	}
}

fn Guard_Text(Guard:Option<&Value>) -> String {

	match Guard {
		Some(Guard) if !Guard.is_null() => {
			format!("{}|{}", Str(Guard, "Condition"), Str(Guard, "YieldTo"),)
		},

		_ => String::new(),
	}
}

/// Publish typed MainThreadProtocol rows to an explicit store path.
pub fn Publish_To(
	StorePath:&Path,

	Rows:&[Store::Derived::Row::Type],
) -> Result<usize, String> {

	Store::Derived::Publish::Fn(StorePath, Rows)
}

/// Publish typed MainThreadProtocol rows to the shared derived store.
pub fn Publish(
	StorePath:&Path,

	Rows:&[Store::Derived::Row::Type],
) -> Result<usize, String> {

	Publish_To(StorePath, Rows)
}

#[derive(Clone, Debug)]
struct StockCustomer {

	File:String,

	Class:String,

	Methods:BTreeSet<String>,
}

fn MatchBrace(Text:&str, Start:usize) -> Option<usize> {

	let mut Depth = 0usize;

	for (Offset, Character) in Text[Start..].char_indices() {
		if Character == '{' {
			Depth += 1;
		} else if Character == '}' {
			Depth -= 1;

			if Depth == 0 {
				return Some(Start + Offset);
			}
		}
	}

	None
}

fn ExtractClassMethods(Body:&str) -> BTreeSet<String> {

	let mut Methods = BTreeSet::new();

	for RawLine in Body.lines() {
		let mut Line = RawLine.trim_start();

		loop {
			let mut Stripped = false;

			for Modifier in [
				"public",

				"private",

				"protected",

				"static",

				"async",

				"override",

				"readonly",

				"get",

				"set",
			] {
				if let Some(Rest) = Line.strip_prefix(Modifier) {
					if Rest
						.chars()
						.next()
						.map(|Character| Character.is_whitespace())
						.unwrap_or(false)

					{
						Line = Rest.trim_start();

						Stripped = true;

						break;
					}
				}
			}

			if !Stripped {
				break;
			}
		}

		if !Line.starts_with('$') {
			continue;
		}

		let End = Line
			.find(|Character:char| {
				!(Character.is_alphanumeric()
					|| Character == '_'
					|| Character == '$')
			})
			.unwrap_or(Line.len());

		let Name = &Line[..End];

		let Rest = Line[End..].trim_start();

		if Rest.starts_with('(') || Rest.starts_with('<') {
			Methods.insert(Name.to_string());
		}
	}

	Methods
}

fn InferStockCustomers(
	LandRoot:&Path,

	Upstream:&BTreeMap<
		String,

		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),

	>,
) -> Result<BTreeMap<String, Vec<StockCustomer>>, String> {

	let Directory = LandRoot.join(Constants::StockRoot);

	let Entries = std::fs::read_dir(&Directory).map_err(|Why| {
		format!(
			"main-thread protocol: stock customer directory {} not readable: {Why}",

			Constants::StockRoot
		)
	})?;

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	for Entry in Entries {
		let Path = Entry
			.map_err(|Why| {
				format!("main-thread protocol: stock entry error: {Why}")
			})?
			.path();

		let Name =
			Path.file_name().and_then(|Name| Name.to_str()).unwrap_or("");

		if Name.starts_with("mainThread") && Name.ends_with(".ts") {
			Files.push(Path);
		}
	}

	Files.sort();

	let mut ByShape:BTreeMap<String, Vec<StockCustomer>> = BTreeMap::new();

	for Path in Files {
		let Text = std::fs::read_to_string(&Path).map_err(|Why| {
			format!(
				"main-thread protocol: stock customer {} not readable: {Why}",

				Path.display()
			)
		})?;

		let File = Path
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("")
			.to_string();

		let mut Search = 0usize;

		while let Some(Relative) = Text[Search..].find("class ") {
			let Start = Search + Relative + "class ".len();

			let Rest = &Text[Start..];

			let ClassLength = Rest
				.char_indices()
				.take_while(|(_, Character)| {
					Character.is_alphanumeric()

						|| *Character == '_'
						|| *Character == '$'
				})
				.map(|(Index, Character)| Index + Character.len_utf8())
				.last()
				.unwrap_or(0);

			if ClassLength == 0 {
				Search = Start;

				continue;
			}

			let Class = Rest[..ClassLength].to_string();

			let After = Start + ClassLength;

			let Some(BraceRelative) = Text[After..].find('{') else {
				break;
			};

			let Declaration = &Text[After..After + BraceRelative];

			let Brace = After + BraceRelative;

			let Some(End) = MatchBrace(&Text, Brace) else {
				break;
			};

			if let Some(ImplementsPosition) = Declaration.find("implements") {
				let Implements =
					&Declaration[ImplementsPosition + "implements".len()..];

				let mut ShapeTokens:Vec<String> = Vec::new();

				for Part in Implements.split(',') {
					let Trimmed = Part.trim();

					let Token =
						Trimmed.rsplit('.').next().unwrap_or(Trimmed).trim();

					if Token.starts_with("MainThread")

						&& Token.contains("Shape")

						&& Token.chars().all(|Character| {
							Character.is_alphanumeric() || Character == '_'
						}) {
						ShapeTokens.push(Token.to_string());
					}
				}

				if !ShapeTokens.is_empty() {
					let Methods = ExtractClassMethods(&Text[Brace + 1..End]);

					for Shape in ShapeTokens {
						ByShape.entry(Shape).or_default().push(StockCustomer {
							File:File.clone(),
							Class:Class.clone(),
							Methods:Methods.clone(),
						});
					}
				}
			}

			Search = End + 1;
		}
	}

	let mut ShapeMethods:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		ShapeMethods.entry(Shape.clone()).or_default().insert(Method.clone());
	}

	for (Shape, Methods) in ShapeMethods {
		if let Some(Customers) = ByShape.get(&Shape) {
			for Method in Methods {
				if !Customers
					.iter()
					.any(|Customer| Customer.Methods.contains(&Method))

				{
					let Found = Customers
						.iter()
						.map(|Customer| {
							format!("{}#{}", Customer.File, Customer.Class)
						})
						.collect::<Vec<String>>()
						.join(", ");

					return Err(format!(
						"main-thread protocol: stock customer for {Shape} found ({Found}) but method {Method} was not found; parser drift or inherited method"
					));
				}
			}
		}
	}

	Ok(ByShape)
}

fn Json(Value:&Value) -> String {

	let mut Bytes:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Serializer =
		serde_json::Serializer::with_formatter(&mut Bytes, Formatter);

	if Value.serialize(&mut Serializer).is_err() {
		return String::new();
	}

	String::from_utf8(Bytes).unwrap_or_default()
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Sample_Fact() -> Store::Upstream::VSCodeProtocolMethod::Type {
		Store::Upstream::VSCodeProtocolMethod::Type {
			Owner:"MainThreadSampleShape".to_string(),

			OwnerKind:"Shape".to_string(),

			Method:"$sample".to_string(),

			Channel:"MainThreadSample".to_string(),

			Params:vec![
				Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
					Name:"values".to_string(),

					Type:"string[]".to_string(),

					Optional:false,

					Rest:true,
				},

				Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
					Name:"count".to_string(),

					Type:"number".to_string(),

					Optional:true,

					Rest:false,
				},
			],

			ParamTypes:vec!["SampleType".to_string()],

			Return:"Promise<number>".to_string(),

			ReturnNames:vec!["Promise".to_string()],

			ReturnOptionalThenable:true,

			ReturnVoid:false,

			TypeParams:Vec::new(),

			Event:false,

			Register:false,
		}
	}

	#[test]
	fn Parameter_Shape_Flattens_Optional_And_Rest() {
		assert_eq!(
			Parameter_Text("values", "string[]", false, true),

			"...values:string[]"
		);

		assert_eq!(
			Parameter_Text("count", "number", true, false),

			"count:number?"
		);
	}

	#[test]
	fn Async_Flag_Tracks_Promise_Thenable_And_Optional_Thenable() {
		assert!(Is_Async("Promise<number>", false));

		assert!(Is_Async("Thenable<string>", false));

		assert!(Is_Async("number", true));

		assert!(!Is_Async("void", false));
	}

	#[test]
	fn Payload_Flatten_Is_Deterministic() {
		assert_eq!(Payload_Text(&json!({"Kind": "Positional"})), "Positional");

		assert_eq!(
			Payload_Text(&json!({"Kind": "ChatBuffers", "ArgumentIndex": 2})),

			"ChatBuffers:2"
		);

		assert_eq!(
			Payload_Text(&json!({
				"Kind": "Object",
				"Fields": {"Second": 1, "First": 0}
			})),

			"Object:First=0,Second=1"
		);
	}

	#[test]
	fn Derived_Row_Validates_And_Round_Trips_Through_Codec() {
		let Fact = Sample_Fact();

		let Parameters = Params(&Fact);

		let Contract = json!({
			"EventForwarding": "None",
			"Guard": {"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"},
			"MountainForward": false,
			"MountainReply": "None",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"ProviderIdOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"RequiresReplyRouting": true,
			"SideEffect": "None",
			"StockReply": "AwaitRenderer",
		});

		let Row = Derived_Row(
			"MainThreadSampleShape/$sample",

			"MainThreadSampleShape",

			"$sample",

			&Fact,

			"sample",

			"StockRenderer",

			"stock renderer owns the method; renderer-reply-only wait required",

			&Parameters,

			&json!({"Fields": {"Count": 1}, "Kind": "Object"}),

			&Contract,

			"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
		);

		Row.Validate().expect("valid MainThreadProtocol row");

		assert_eq!(Row.Kind, Store::Derived::Kind::Enum::MainThreadProtocol);

		assert_eq!(Row.Key, "MainThreadSampleShape/$sample");

		assert_eq!(Row.Provenance, "Maintain.Codegen.MainThreadProtocol");

		let Column = |Name:&str| {
			Row.Values
				.iter()
				.find(|Each| Each.Name == Name)
				.map(|Each| Each.Value.clone())
		};

		assert_eq!(
			Column("Direction"),

			Some(Store::Derived::Value::Enum::Text(
				"ExtHostToMainThread".into()
			))
		);

		assert_eq!(
			Column("Request"),

			Some(Store::Derived::Value::Enum::Text("sample".into()))
		);

		assert_eq!(
			Column("Response"),

			Some(Store::Derived::Value::Enum::Text("Promise<number>".into()))
		);

		assert_eq!(
			Column("ParameterShape"),

			Some(Store::Derived::Value::Enum::TextList(vec![
				"...values:string[]".into(),

				"count:number?".into(),
			]))
		);

		assert_eq!(
			Column("Owner"),

			Some(Store::Derived::Value::Enum::Text("StockRenderer".into()))
		);

		assert_eq!(
			Column("Async"),

			Some(Store::Derived::Value::Enum::Flag(true))
		);

		assert_eq!(
			Column("Channels"),

			Some(Store::Derived::Value::Enum::TextList(vec![
				"MainThreadSample".into()
			]))
		);

		assert_eq!(
			Column("Payload"),

			Some(Store::Derived::Value::Enum::Text("Object:Count=1".into()))
		);

		assert_eq!(
			Column("RawRelay"),

			Some(Store::Derived::Value::Enum::Flag(true))
		);

		assert_eq!(
			Column("MountainForward"),

			Some(Store::Derived::Value::Enum::Flag(false))
		);

		assert_eq!(
			Column("StockReply"),

			Some(Store::Derived::Value::Enum::Text("AwaitRenderer".into()))
		);

		assert_eq!(
			Column("MountainReply"),

			Some(Store::Derived::Value::Enum::Text("None".into()))
		);

		assert_eq!(
			Column("RequiresReplyRouting"),

			Some(Store::Derived::Value::Enum::Flag(true))
		);

		assert_eq!(
			Column("Guard"),

			Some(Store::Derived::Value::Enum::Text(
				"NativeExtensionHostRPC|Stock".into()
			))
		);

		let Bytes = Store::Derived::Codec::Encode(&Row).expect("encode row");

		let Decoded =
			Store::Derived::Codec::Decode(&Bytes).expect("decode row");

		assert_eq!(Decoded, Row);
	}

	#[test]
	fn Contract_Rejects_Implicit_Both_Paths_And_Implicit_Split() {
		let mut Errors = Vec::new();

		let Row = json!({
			"Event": false,
			"EventForwarding": "None",
			"Guard": {"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"},
			"Method": "$sample",
			"MountainForward": true,
			"MountainReply": "RelayResult",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"Owner": "StockRenderer",
			"ProviderIdOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"Register": false,
			"RequiresReplyRouting": true,
			"ReturnVoid": false,
			"SideEffect": "StockOnly",
			"StockReply": "AwaitRenderer",
		});

		Validate_Contract("MainThreadSampleShape/$sample", &Row, &mut Errors);

		assert!(Errors.iter().any(|Each| Each.contains(
			"RawRelay and MountainForward are both true without an explicit non-overlapping side-effect contract"
		)));

		assert!(Errors.iter().any(|Each| {
			Each.contains(
				"MountainForward must be true iff Owner is Mountain or Split",
			)
		}));
	}

	#[test]
	fn Contract_Rejects_Split_Without_Non_Overlapping_Side_Effect() {
		let mut Errors = Vec::new();

		let Row = json!({
			"Event": false,
			"EventForwarding": "None",
			"Guard": null,
			"Method": "$sample",
			"MountainForward": true,
			"MountainReply": "RelayResult",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"Owner": "Split",
			"ProviderIdOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"Register": false,
			"RequiresReplyRouting": true,
			"ReturnVoid": false,
			"SideEffect": "StockOnly",
			"StockReply": "None",
		});

		Validate_Contract("MainThreadSampleShape/$sample", &Row, &mut Errors);

		assert!(Errors.iter().any(|Each| {
			Each.contains(
				"Split requires RawRelay, MountainForward and SideEffect NonOverlapping",
			)
		}));
	}

	#[test]
	fn Contract_Accepts_Explicit_Non_Overlapping_Split() {
		let mut Errors = Vec::new();

		let Row = json!({
			"Event": false,
			"EventForwarding": "None",
			"Guard": null,
			"Method": "$sample",
			"MountainForward": true,
			"MountainReply": "RelayResult",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"Owner": "Split",
			"ProviderIdOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"Register": false,
			"RequiresReplyRouting": true,
			"ReturnType": "Promise<number>",
			"ReturnVoid": false,
			"SideEffect": "NonOverlapping",
			"StockReply": "None",
		});

		Validate_Contract("MainThreadSampleShape/$sample", &Row, &mut Errors);

		assert!(
			Errors.is_empty(),

			"explicit non-overlapping Split must be accepted: {Errors:?}"
		);
	}

	#[test]
	fn Contract_Rejects_Missing_Explicit_Contract_Fields() {
		let mut Errors = Vec::new();

		let Row = json!({
			"Event": false,
			"Method": "$sample",
			"Owner": "StockRenderer",
			"ReturnType": "void",
		});

		Validate_Contract("MainThreadSampleShape/$sample", &Row, &mut Errors);

		assert!(Errors.iter().any(|Each| {
			Each.contains("RawRelay must be true iff Owner is not Mountain")
		}));

		assert!(Errors.iter().any(|Each| {
			Each.contains("Owner StockRenderer requires a generated Guard")
		}));

		assert!(Errors.iter().any(|Each| Each.contains("invalid StockReply")));

		assert!(
			Errors
				.iter()
				.any(|Each| Each.contains("ObjectKey must be non-empty"))
		);
	}

	#[test]
	fn Contract_Helpers_Derive_Explicit_Stock_Contract() {
		let Fact = Sample_Fact();

		assert_eq!(
			Side_Effect_Of("$sample", &Fact, "StockRenderer"),

			"StockOnly"
		);

		assert_eq!(
			Side_Effect_Of("$getTunnels", &Fact, "StockRenderer"),

			"None"
		);

		assert_eq!(
			Object_Key("MainThreadLanguageFeaturesShape"),

			"language.features"
		);

		assert_eq!(Object_Key("MainThreadSCMShape"), "scm");

		assert_eq!(Object_Key("MainThreadChatAgentsShape2"), "chat.agents");

		assert_eq!(Event_Forwarding_Of(false, "StockRenderer", false), "None");

		assert_eq!(
			Event_Forwarding_Of(true, "StockRenderer", false),

			"RawOnly"
		);

		assert_eq!(
			Guard_Of("StockRenderer"),

			json!({"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"})
		);

		assert_eq!(
			Guard_Of("Mountain"),

			json!({"Condition": "OriginExtHost", "YieldTo": "Mountain"})
		);

		assert!(Guard_Of("Split").is_null());
	}

	#[test]
	fn Generator_Publishes_Rows_To_Store_At_Emit_Boundary() {
		let Own = include_str!("MainThreadProtocol.rs");

		assert!(Own.contains(concat!(
			"Store::Derived::Publish::Fn(",

			"StorePath, Rows)"
		)));

		assert!(Own.contains(concat!(
			"Kind:Store::Derived::Kind::Enum::",

			"MainThreadProtocol"
		)));

		assert!(Own.contains(concat!("if ", "!DryRun {")));

		assert!(!Own.contains(concat!("MainThreadProtocol", ".json")));

		let Run = include_str!("../Engine/Run.rs");

		assert!(Run.contains("MainThreadProtocol::Fn::Fn(LandRoot, DryRun)"));

		let Derive = include_str!("../../Build/Driver/Derive.rs");

		assert!(
			Derive.contains("Codegen::Engine::All::Fn::Fn(LandRoot, false)")
		);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde::Serialize;

use serde_json::{Map, Value, json};

use crate::Runtime::Error::{Enum, Result::Type};
