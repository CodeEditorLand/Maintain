//! # CodegenMainThreadProtocol::MainThreadProtocol: emit the Cocoon MainThread wire, ownership and parameter-shape table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`) and the typed authored policy owner
//!   (`CodegenMainThreadProtocol::MainThreadProtocol::Policy::Authored`),
//!   derive one row for every upstream `MainThread*Shape` method, declared or
//!   inherited through upstream interface heritage (wire name, ownership,
//!   parameter shape, payload mapping), in the pure `Derived_Rows`
//!   step, render the TypeScript module through `Render` wrapped in
//!   `Emit::Skip::Fn` keyed on the already-computed `Source_Digest` (protocol
//!   facts plus policy source), the renderer identity/version and the producer,
//!   and write `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   through `Generator::Codegen::Engine::Emit::Write` only when bytes differ
//!   and `DryRun` is false; the shared write stage gates the changed `.ts`
//!   output once at its real path. A pre-render hit whose existing output still
//!   matches its recorded SHA-256 skips `Render` and the write and reports
//!   unchanged; a miss renders, writes and records the pre-render marker on a
//!   real run.
//! - `Derived_Rows` is the pure derivation: it validates facts and policy,
//!   reads the stock MainThread customers, and returns the method rows, raw
//!   method contracts, shape rows, provenance and typed derived rows; `Render`
//!   only formats those values into the TypeScript text. The pre-render skip
//!   wraps only `Render`, so a hit never changes the derived rows or their
//!   publication and never adds a cache file or table (mechanism: one
//!   `Hosted::Stage::Cache` pre-render marker keyed by `Source_Digest`,
//!   renderer identity/version and producer).
//! - `Fn` derives and publishes the same derived rows into the shared redb
//!   derived-knowledge store (`<LandRoot>/Target/Knowledge.redb`,
//!   `Kind::MainThreadProtocol`) through `Store::Derived::Publish::Fn` on every
//!   real run (`DryRun` false), including a pre-render hit. One row per
//!   protocol method id (`Shape/Method`) carries `Direction`, `Request`,
//!   `Response`, `ParameterShape` (text list), `Owner`, `Policy`, `Async`
//!   (flag), `Channels` (text list) plus `Shape`, `Method`, `Wire`,
//!   `TypeNames`, `ReturnVoid`, `Event`, `Register`, `Payload`, `RawRelay`,
//!   `MountainForward`, `StockReply`, `MountainReply`, `RequiresReplyRouting`,
//!   `EventForwarding`, `Refresh`, `SideEffect`, `ProviderIDOwner`,
//!   `ObjectKey`, `Guard` and `Origin`; provenance is
//!   `Maintain.Codegen.MainThreadProtocol` and the source digest is the SHA-256
//!   of the protocol facts and the typed policy owner source. A dry run never
//!   writes the store and may skip `Render` entirely on a pre-render hit
//!   through the same marker without recording.
//! - No JSON artifact is emitted for the protocol table: the Rest protocol
//!   facts and the typed policy owner are inputs only, and the typed TypeScript
//!   projection stays the compile-time consumer surface.
//! - The emitted module keeps the `MainThreadMethodRows`,
//!   `MainThreadRawMethodContracts` and `MainThreadMethodTable` exports, but
//!   the two row tables are emitted as positional value arrays
//!   (`MainThreadMethodRowValues`, `MainThreadRawMethodContractValues`) and
//!   decoded at load by the thin `DecodeMainThreadMethodRow` and
//!   `DecodeMainThreadRawMethodContract` helpers into the same exported row
//!   objects; `MainThreadParameterShapes` and `MainThreadPayloadByMethod` are
//!   derived at load from `MainThreadMethodRows` (plus the small
//!   `MainThreadLegacyPayloadAliases` table for legacy payload-only aliases),
//!   so the field names, parameter-shape and payload tables are never emitted
//!   twice.
//! - The positional arrays share one deduplicated string pool
//!   (`MainThreadProtocolStringPool`: strings used more than once become
//!   numeric indices) plus compact payload and guard pools; the
//!   `DecodeMainThreadProtocolString`, `DecodeMainThreadPayload`,
//!   `DecodeMainThreadGuard` and row decoders reconstruct fresh row objects,
//!   payload mappings, guards, provider owners and refresh routes with the same
//!   values, order and types.
//! - The emitted module also carries `MainThreadShapeRows` (one row for every
//!   upstream `MainThread*` shape, including the three method-less shapes) and
//!   `MainThreadProtocolDigest` (SHA-256 over the canonical MainContext method
//!   rows `Surface\tMethod\tRelay\tRest:extHost.protocol:<Surface>/<Method>\
//!   n`), so Cocoon's `Protocol/MainContext/Inventory.ts` derives its inventory
//!   from this module alone.
//! - `MUST` refuse an unreviewed MainThread shape, a stale wire override or
//!   legacy row, a payload mapping whose argument index is out of range without
//!   an explicit `AllowOutOfRangeArguments` drift flag, an ambiguous bare-name
//!   payload mapping, an unclassified or implicit `Split` ownership, and a row
//!   that raw-relays and Mountain-forwards without an explicit non-overlapping
//!   side-effect contract (mechanism: collected `Errors` return
//!   `Enum::Manifest` before rendering).
//! - `MUST` derive every row from facts plus the typed policy, never from the
//!   committed generated module (mechanism: only facts and policy are read).
//! - `MUST` include methods inherited through the upstream
//!   `VSCodeProtocolShape::Extends` heritage closure (transitive, own
//!   declarations winning) using the declaring interface's method signature and
//!   the owner/relay/reply/guard policy derived from the declaring interface;
//!   the inheriting shape supplies the row shape, object key and provider
//!   namespace, and the declaring fact supplies the target shape's channel.
//! - `MUST NOT` write or record a pre-render marker in a dry run (mechanism:
//!   `Emit::Skip::Fn` and `Emit::Write` receive `DryRun`, and `Ticket::Record`
//!   is a no-op on a dry run).
//!
//! ## Limits
//!
//! - Does not switch Relay runtime imports; the Cocoon runtime owner wires
//!   `RelayMethod`/`RelayParameters` to the generated module.
//! - Does not compile-check the rendered TypeScript itself; the shared write
//!   stage gates the changed `.ts` output once at its real path.
//! - The derived rows carry the ownership/wire/payload decisions already
//!   derived here; they do not replace the typed TypeScript projection.
//! - The pre-render material is the protocol facts plus policy source digest;
//!   the shared pre-render configuration also covers the renderer, write stage
//!   and machine source trees. Stock customer inference reads the pinned
//!   upstream tree under `Dependency/Microsoft/Dependency/Editor`.
//! - Not yet compiled or registered in a built Maintain binary in this lane;
//!   registration is in `Generator.rs`, `Engine/Verb.rs`, `Engine/Run.rs` and
//!   `Engine/All/Operations.rs`.

pub mod Policy;

mod Constants {
	pub const Facts: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

	pub const Target: &str =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	pub const Producer: &str = "Maintain Codegen MainThreadProtocol";

	pub const Renderer: &str =
		"Codegen::Generator::MainThreadProtocol::Render/2";

	pub const Provenance: &str = "Maintain.Codegen.MainThreadProtocol";

	pub const Direction: &str = "ExtHostToMainThread";

	pub const StockRoot: &str =
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser";
}

/// Emit the generated MainThread protocol table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts cannot be read, the typed policy cannot
/// be derived, or the rendered table or write is refused.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"main-thread protocol: facts not read: {Why}"
			))
		})?;

	let FactsText = serde_json::to_string(&Facts).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"main-thread protocol: facts invalid: {Why}"
		))
	})?;

	let mut Digest_Input = FactsText.into_bytes();

	Digest_Input.extend_from_slice(
		include_str!("MainThreadProtocol/Policy.rs").as_bytes(),
	);

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	// Derive rows on every run: real runs publish them even on a pre-render
	// hit, and dry runs keep the contract validation; the pre-render skip wraps
	// only the TypeScript text render.
	let Derived =
		Derived_Rows(LandRoot, &Facts, &Policy::Authored, &Source_Digest)
			.map_err(RuntimeErrorEnum::Manifest)?;

	let Emitted = ::Generator::Codegen::Engine::Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Constants::Target),
		Constants::Producer,
		Constants::Renderer,
		&Source_Digest,
		DryRun,
		|| Ok(Render(&Derived).into_bytes()),
	)?;

	if !DryRun {
		Publish(&Store_Path, &Derived.Store_Rows).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"main-thread protocol derived store: {Why}"
			))
		})?;
	}

	Ok(Emitted.Changed)
}

fn Str(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn IsOwner(Owner: &str) -> bool {
	matches!(Owner, "StockRenderer" | "Mountain" | "Split")
}

fn Bare_Method(Method: &str) -> &str {
	Method.strip_prefix('$').unwrap_or(Method)
}

fn Is_Event_Like(
	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,
) -> bool {
	Fact.Event || Method.starts_with("$emit")
}

fn Word_Parts(Text: &str) -> Vec<String> {
	let mut Parts: Vec<String> = Vec::new();

	let mut Current = String::new();

	let Characters: Vec<char> = Text.chars().collect();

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

fn Shape_Core(Shape: &str) -> String {
	let Without_Prefix = Shape.strip_prefix("MainThread").unwrap_or(Shape);

	let Without_Digits = Without_Prefix
		.trim_end_matches(|Character: char| Character.is_ascii_digit());

	Without_Digits.strip_suffix("Shape").unwrap_or(Without_Digits).to_string()
}

fn Object_Key(Shape: &str) -> String {
	let Core = Shape_Core(Shape);

	let Parts = Word_Parts(&Core);

	if Parts.is_empty() { Core.to_ascii_lowercase() } else { Parts.join(".") }
}

fn Side_Effect_Of(
	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,

	Owner: &str,
) -> String {
	if Owner == "Split" {
		return "NonOverlapping".to_string();
	}

	if Is_Event_Like(Method, Fact) {
		return "None".to_string();
	}

	let Lower = Bare_Method(Method).to_ascii_lowercase();

	if [
		"get", "list", "search", "resolve", "compute", "count", "fetch",
		"stat", "read", "check", "is", "has", "find", "query", "select",
		"report", "provide", "tokens", "fileis", "as", "custom", "validate",
		"trystart", "load", "lookup",
	]
	.iter()
	.any(|Prefix| Lower.starts_with(*Prefix))
		&& ![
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
		]
		.iter()
		.any(|Prefix| Lower.starts_with(*Prefix))
	{
		return "None".to_string();
	}

	if Owner == "Mountain" {
		"MountainOnly".to_string()
	} else {
		"StockOnly".to_string()
	}
}

fn Event_Forwarding_Of(
	Event_Like: bool,

	Owner: &str,

	Has_Refresh: bool,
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

fn Guard_Of(Owner: &str) -> Value {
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

fn Is_Valid_Side_Effect(Value: &str) -> bool {
	matches!(Value, "None" | "StockOnly" | "MountainOnly" | "NonOverlapping")
}

fn Is_Valid_Event_Forwarding(Value: &str) -> bool {
	matches!(Value, "None" | "RawOnly" | "MountainAndSky" | "RefreshRoute")
}

fn Is_Valid_Origin(Value: &str) -> bool {
	matches!(
		Value,
		"ExtHost" | "MountainNative" | "Wind" | "Test" | "Native" | "Any"
	)
}

fn Validate_Refresh_Route(Key: &str, Route: &Value, Errors: &mut Vec<String>) {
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

fn Validate_Contract(Key: &str, Row: &Value, Errors: &mut Vec<String>) {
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

	if (EventForwarding == "RefreshRoute")
		!= Row.get("Refresh").map(|Each| !Each.is_null()).unwrap_or(false)
	{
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
		Row.get("ProviderIDOwner").map(|Each| !Each.is_null()).unwrap_or(false);

	if Register != Has_Provider {
		Errors.push(format!(
			"contract for {Key}: ProviderIDOwner must be present exactly for Register rows"
		));
	}

	if Has_Provider {
		if let Some(Provider) = Row.get("ProviderIDOwner") {
			if Str(Provider, "Namespace").is_empty()
				|| Str(Provider, "Key").is_empty()
			{
				Errors.push(format!(
					"contract for {Key}: ProviderIDOwner needs Namespace and Key"
				));
			}

			if !matches!(
				Str(Provider, "MintedBy").as_str(),
				"Stock" | "Mountain" | "Sky"
			) {
				Errors.push(format!(
					"contract for {Key}: ProviderIDOwner.MintedBy must be Stock, Mountain or Sky"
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

fn Params(Fact: &Store::Upstream::VSCodeProtocolMethod::Type) -> Vec<Value> {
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
	Key: &str,

	Mapping: &Policy::PayloadShape,

	Parameters: &[Value],

	Errors: &mut Vec<String>,
) -> Option<Value> {
	match &Mapping.Kind {
		Policy::PayloadKind::Object(Source) => {
			let mut Fields = Map::new();

			for (Field, Index) in Source.iter() {
				if *Index >= Parameters.len()
					&& !Mapping.AllowOutOfRangeArguments
				{
					Errors.push(format!(
						"PayloadShapes.{Key}: field {Field} references argument {Index}, but upstream has {} parameter(s); fix the mapping or set AllowOutOfRangeArguments with a documented reason",

						Parameters.len()
					));
				}

				Fields.insert((*Field).to_string(), json!(*Index));
			}

			Some(json!({ "Fields": Value::Object(Fields), "Kind": "Object" }))
		},

		Policy::PayloadKind::ChatBuffers(Index) => {
			if *Index >= Parameters.len() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ChatBuffers ArgumentIndex {Index} is outside {} upstream parameter(s)",

					Parameters.len()
				));
			}

			Some(json!({ "ArgumentIndex": *Index, "Kind": "ChatBuffers" }))
		},

		Policy::PayloadKind::ShowTextDocument => {
			if Parameters.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ShowTextDocument requires at least one parameter"
				));
			}

			Some(json!({ "Kind": "ShowTextDocument" }))
		},

		Policy::PayloadKind::Positional => {
			Some(json!({ "Kind": "Positional" }))
		},
	}
}

/// Pure derived MainThread protocol rows plus the render inputs they carry.
struct Derived {
	Rows: BBTreeMap<String, Value>,

	Raw_Method_Table: BBTreeMap<String, Value>,

	Shape_Rows: Map<String, Value>,

	Protocol_Digest: String,

	Provenance: Value,

	Method_Table: BBTreeMap<String, String>,

	Legacy_Payload_Aliases: BBTreeMap<String, String>,

	Legacy_Wire_Table: Map<String, Value>,

	SCM_Surfaces: Vec<String>,

	Ambiguous_Names: Vec<String>,

	Drift_Methods: Vec<String>,

	Stock_Count: usize,

	Mountain_Count: usize,

	Split_Count: usize,

	Await_Renderer_Count: usize,

	Reply_Routing_Count: usize,

	Authored_Ownership_Count: usize,

	Store_Rows: Vec<Store::Derived::Row::DerivedRowType>,
}

/// Ordered heritage closure of one shape: each extended interface followed by
/// its own heritage depth-first, guarded against cycles.
fn Heritage_Chain(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,
	Shape: &str,
) -> Vec<String> {
	let mut Chain = Vec::new();

	let mut Visited: BBTreeSet<String> = BBTreeSet::new();

	Visited.insert(Shape.to_string());

	Push_Heritage(Facts, Shape, &mut Visited, &mut Chain);

	Chain
}

fn Push_Heritage(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,
	Shape: &str,
	Visited: &mut BBTreeSet<String>,
	Chain: &mut Vec<String>,
) {
	let Some(Row) = Facts.Shapes.iter().find(|Each| Each.Name == Shape) else {
		return;
	};

	for Base in Row.Extends.iter() {
		if !Visited.insert(Base.clone()) {
			continue;
		}

		Chain.push(Base.clone());

		Push_Heritage(Facts, Base, Visited, Chain);
	}
}

/// Collect every effective upstream MainThread method (declared or inherited)
/// and the interface declaring each method key.
pub fn Collect_Upstream_Methods(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,
) -> (
	BBTreeMap<String, (String, String, Store::Upstream::VSCodeProtocolMethod::Type)>,
	BBTreeMap<String, String>,
) {
	let mut Upstream: BBTreeMap<
		String,
		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),
	> = BBTreeMap::new();

	let mut Declaring: BBTreeMap<String, String> = BBTreeMap::new();

	for Shape in Facts.Shapes.iter() {
		if !Shape.Name.starts_with("MainThread") {
			continue;
		}

		let Channel = Facts
			.Channels
			.iter()
			.find(|Each| Each.Shape == Shape.Name)
			.map(|Each| Each.Name.clone())
			.unwrap_or_else(|| Shape.Name.clone());

		for Method in Facts.Shape_Methods(&Shape.Name) {
			let Key = format!("{}/{}", Shape.Name, Method.Method);

			Declaring.insert(Key.clone(), Shape.Name.clone());

			Upstream.insert(
				Key,
				(Shape.Name.clone(), Method.Method.clone(), Method.clone()),
			);
		}

		for Base in Heritage_Chain(Facts, &Shape.Name) {
			for Method in Facts.Shape_Methods(&Base) {
				let Key = format!("{}/{}", Shape.Name, Method.Method);

				if Upstream.contains_key(Key.as_str()) {
					continue;
				}

				let mut Inherited = Method.clone();

				Inherited.Channel = Channel.clone();

				Declaring.insert(Key.clone(), Base.clone());

				Upstream.insert(
					Key,
					(Shape.Name.clone(), Method.Method.clone(), Inherited),
				);
			}
		}
	}

	(Upstream, Declaring)
}

fn Derived_Rows(
	LandRoot: &Path,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Authored: &Policy::MainThreadProtocolPolicy,

	Source_Digest: &str,
) -> Result<Derived, String> {
	let mut Errors: Vec<String> = Vec::new();

	let (Upstream, Declaring_By_Key) = Collect_Upstream_Methods(Facts);

	// --- wire names ------------------------------------------------------
	let Wire = &Authored.WireDerivation;

	let SCMSurfaces: Vec<String> =
		Wire.SCMSurfaces.iter().map(|Each| (*Each).to_string()).collect();

	let AmbiguousNames: Vec<String> =
		Wire.AmbiguousNames.iter().map(|Each| (*Each).to_string()).collect();

	let mut MethodTable: BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, (Shape, Method, _)) in &Upstream {
		let Bare = Method.strip_prefix('$').unwrap_or(Method);

		let WireName = match Authored.WireOverride(Key) {
			Some(Override) => {
				let Name = Override.Wire.to_string();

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

	for Row in Wire.WireOverrides.iter() {
		let Key = Row.Key;

		if !Upstream.contains_key(Key) {
			Errors.push(format!(
				"WireOverrides.{Key}: method is not declared in upstream MainThread facts; move it to LegacyWireRows or remove it"
			));
		}
	}

	for Row in Wire.LegacyWireRows.iter() {
		let Key = Row.Key;

		if Upstream.contains_key(Key) {
			Errors.push(format!(
				"LegacyWireRows.{Key}: method is now declared upstream; move it to WireOverrides or remove it"
			));
		}

		let Name = Row.Wire;

		if Name.is_empty() {
			Errors.push(format!(
				"LegacyWireRows.{Key}: Wire must be a non-empty string"
			));
		}

		MethodTable.insert(Key.to_string(), Name.to_string());
	}

	// --- ownership policy (authored exceptions only) ---------------------
	let Ownership = &Authored.Ownership;

	let Ownership_Exceptions = Ownership.Exceptions;

	let Refresh_Routes = Ownership.RefreshRoutes;

	let Raw_Method_Contracts = Ownership.RawMethodContracts;

	for Row in Ownership_Exceptions.iter() {
		let Key = Row.Key;

		if !Upstream.contains_key(Key) {
			Errors.push(format!(
				"Ownership.Exceptions.{Key}: stale exception; no upstream MainThread method matches"
			));

			continue;
		}

		if Row.Reason.is_empty() {
			Errors.push(format!(
				"Ownership.Exceptions.{Key}: exception needs a Reason"
			));
		}

		let Owner = Row.Owner;

		if !IsOwner(Owner) {
			Errors.push(format!(
				"Ownership.Exceptions.{Key}: Owner must be StockRenderer, Mountain or Split"
			));
		}

		if Owner == "Split" && Row.SideEffect != Some("NonOverlapping") {
			Errors.push(format!(
				"Ownership.Exceptions.{Key}: Split requires SideEffect NonOverlapping and a documented non-overlapping side-effect contract"
			));
		}

		if let Some(SideEffect) = Row.SideEffect {
			if !Is_Valid_Side_Effect(SideEffect) {
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: unknown SideEffect {SideEffect}"
				));
			}
		}

		if let Some(Origin) = Row.Origin {
			if !Is_Valid_Origin(Origin) {
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: unknown Origin {Origin}"
				));
			}
		}

		if let Policy::GuardSetting::Guard(Guard) = &Row.Guard {
			if !matches!(
				Guard.Condition,
				"NativeExtensionHostRPC" | "OriginExtHost"
			) || !matches!(Guard.YieldTo, "Stock" | "Mountain")
			{
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: Guard must name Condition NativeExtensionHostRPC|OriginExtHost and YieldTo Stock|Mountain"
				));
			}
		}

		if let Policy::ProviderIDOwnerSetting::Owner(Provider) =
			&Row.ProviderIDOwner
		{
			if Provider.Namespace.is_empty()
				|| Provider.Key.is_empty()
				|| !matches!(Provider.MintedBy, "Stock" | "Mountain" | "Sky")
			{
				Errors.push(format!(
					"Ownership.Exceptions.{Key}: ProviderIDOwner needs Namespace, MintedBy Stock|Mountain|Sky and Key"
				));
			}
		}
	}

	for Route in Refresh_Routes.iter() {
		let Key = Route.Key;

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

		if Route.Reason.is_empty() {
			Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: route needs a Reason"
			));
		}

		for (Field, Value) in [
			("Feature", Route.Feature),
			("SkyChannel", Route.SkyChannel),
			("MountainEffect", Route.MountainEffect),
		] {
			if Value.is_empty() {
				Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: {Field} must be a non-empty string"
				));
			}
		}
	}

	let mut Bare_Methods: BBTreeSet<String> = BBTreeSet::new();

	for (_, Method, _) in Upstream.values() {
		Bare_Methods.insert(Bare_Method(Method).to_string());
	}

	for Contract in Raw_Method_Contracts.iter() {
		let Name = Contract.Name;

		if !Bare_Methods.contains(Name) {
			Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
			));

			continue;
		}

		if Contract.Reason.is_empty() {
			Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: contract needs a Reason"
			));
		}

		let Owner = Contract.Owner;

		if !IsOwner(Owner) {
			Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: Owner must be StockRenderer, Mountain or Split"
			));
		}

		let RawRelay = Contract.RawRelay;

		let MountainForward = Contract.MountainForward;

		let SideEffect = Contract.SideEffect;

		let RequiresReplyRouting = Contract.RequiresReplyRouting;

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
			&& !(RawRelay && MountainForward && SideEffect == "NonOverlapping")
		{
			Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
			));
		}
	}

	let StockCustomers = InferStockCustomers(LandRoot, Facts, &Upstream)?;

	// --- payload mappings ------------------------------------------------
	let PayloadPolicy = Authored.PayloadShapes;

	let mut PayloadByKey: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut PayloadByMethod: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut LegacyPayloadByMethod: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut Legacy_Payload_Aliases: BBTreeMap<String, String> =
		BBTreeMap::new();

	for Mapping in PayloadPolicy.iter() {
		let Key = Mapping.Method;

		if Mapping.Legacy {
			let AliasOf = Mapping.AliasOf;

			let Some((_, Method, Fact)) = Upstream.get(AliasOf) else {
				Errors.push(format!(
					"PayloadShapes.{Key}: Legacy payload mapping needs AliasOf naming an upstream key, got {AliasOf}"
				));

				continue;
			};

			let MethodKey = Key.rsplit('/').next().unwrap_or(Key).to_string();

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
				LegacyPayloadByMethod.insert(MethodKey.clone(), Clean.clone());

				Legacy_Payload_Aliases
					.insert(MethodKey.clone(), AliasOf.to_string());

				PayloadByMethod.insert(MethodKey, Clean);
			}

			continue;
		}

		let Targets: Vec<String> = if Key.contains('/') {
			if Upstream.contains_key(Key) {
				vec![Key.to_string()]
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

	// --- rows ------------------------------------------------------------
	let mut Rows: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut Store_Rows: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for (Key, (Shape, Method, Fact)) in &Upstream {
		let Declaring =
			Declaring_By_Key.get(Key.as_str()).map(String::as_str).unwrap_or(Shape);

		let Customer = StockCustomers.get(Declaring).and_then(|Customers| {
			Customers.iter().find(|Customer| Customer.Methods.contains(Method))
		});

		let ReturnType = Fact.Return.as_str();

		let Exception = Authored.OwnershipException(Key);

		let Override_Owner = Exception.map(|Row| Row.Owner);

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
			.and_then(|Row| Row.SideEffect)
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

		let Refresh = Authored.RefreshRoute(Key).map(|Route| {
			json!({
				"Feature": Route.Feature,
				"MountainEffect": Route.MountainEffect,
				"SkyChannel": Route.SkyChannel,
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

		let ProviderIDOwner = if Register {
			match Exception.map(|Row| &Row.ProviderIDOwner) {
				Some(Policy::ProviderIDOwnerSetting::Owner(Provider)) => {
					Some(json!({
						"Key": Provider.Key,
						"MintedBy": Provider.MintedBy,
						"Namespace": Provider.Namespace,
					}))
				},

				Some(Policy::ProviderIDOwnerSetting::Null) => None,

				_ => {
					if Owner == "Split" {
						Errors.push(format!(
							"ownership for {Key}: Split registration requires an authored ProviderIDOwner exception"
						));

						None
					} else {
						Some(json!({
							"Key": Key,
							"MintedBy": if Owner == "Mountain" { "Mountain" } else { "Stock" },
							"Namespace": Object_Key(Shape),
						}))
					}
				},
			}
		} else {
			None
		};

		let ObjectKey = Exception
			.and_then(|Row| Row.ObjectKey)
			.map(str::to_string)
			.unwrap_or_else(|| Object_Key(Shape));

		let Guard = match Exception.map(|Row| &Row.Guard) {
			Some(Policy::GuardSetting::Null) => Value::Null,

			Some(Policy::GuardSetting::Guard(Guard)) => {
				json!({
					"Condition": Guard.Condition,
					"YieldTo": Guard.YieldTo,
				})
			},

			_ => Guard_Of(&Owner),
		};

		let Origin = Exception
			.and_then(|Row| Row.Origin)
			.map(str::to_string)
			.unwrap_or_else(|| "ExtHost".to_string());

		let Reason = if let Some(Exception) = Exception {
			let Text = Exception.Reason.to_string();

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
			"ProviderIDOwner": ProviderIDOwner,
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

		Store_Rows.push(Derived_Row(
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

	// --- legacy payload aliases: derived at load from the aliased row ------
	for (MethodKey, AliasOf) in &Legacy_Payload_Aliases {
		if Rows.get(AliasOf.as_str()).and_then(|Row| Row.get("Payload"))
			!= PayloadByMethod.get(MethodKey)
		{
			Errors.push(format!(
				"PayloadShapes.{MethodKey}: legacy payload alias {AliasOf} does not match the aliased MainThreadMethodRow payload"
			));
		}
	}

	// --- row key coherence: the record key is Shape/Method ----------------
	for (Key, Row) in &Rows {
		let Derived_Key =
			format!("{}/{}", Str(Row, "Shape"), Str(Row, "Method"));

		if *Key != Derived_Key {
			Errors.push(format!(
				"MainThreadMethodRows.{Key}: row key {Derived_Key} must equal Shape/Method"
			));
		}
	}

	// --- explicit raw-method contracts (shape-less raw ext-host lookup) ---
	let mut Raw_Method_Rows: BBTreeMap<String, Vec<&Value>> = BBTreeMap::new();

	for Row in Rows.values() {
		let Name = Bare_Method(&Str(Row, "Method")).to_string();

		Raw_Method_Rows.entry(Name).or_default().push(Row);
	}

	for Contract in Raw_Method_Contracts.iter() {
		let Name = Contract.Name;

		if !Raw_Method_Rows.contains_key(Name) {
			Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
			));
		}
	}

	let mut Raw_Method_Table: BBTreeMap<String, Value> = BBTreeMap::new();

	for (Name, Method_Rows) in &Raw_Method_Rows {
		let Owners: BBTreeSet<String> =
			Method_Rows.iter().map(|Row| Str(Row, "Owner")).collect();

		let Shapes: BBTreeSet<String> =
			Method_Rows.iter().map(|Row| Str(Row, "Shape")).collect();

		let Ambiguous = Method_Rows.len() > 1;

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
		) = if let Some(Policy_Row) = Authored.RawMethodContract(Name) {
			let Owner = Policy_Row.Owner.to_string();

			let RawRelay = Policy_Row.RawRelay;

			let MountainForward = Policy_Row.MountainForward;

			let StockReply = Policy_Row.StockReply.to_string();

			let MountainReply = Policy_Row.MountainReply.to_string();

			let RequiresReplyRouting = Policy_Row.RequiresReplyRouting;

			let EventForwarding = Policy_Row.EventForwarding.to_string();

			let SideEffect = Policy_Row.SideEffect.to_string();

			let Guard = match &Policy_Row.Guard {
				Policy::GuardSetting::Guard(Guard) => {
					json!({
						"Condition": Guard.Condition,
						"YieldTo": Guard.YieldTo,
					})
				},

				_ => Value::Null,
			};

			let Origin = Policy_Row.Origin.to_string();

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
				Policy_Row.Reason.to_string(),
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

			let Event_Set: BBTreeSet<String> = Method_Rows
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

			let Side_Set: BBTreeSet<String> =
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
				"ExtHost".to_string(),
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
	let mut Object_Owners: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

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

	let mut Namespace_Minters: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	for Row in Rows.values() {
		if let Some(Provider) = Row.get("ProviderIDOwner") {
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

	let mut Shape_Rows: Map<String, Value> = Map::new();

	for Shape in Facts.Shapes.iter() {
		if !Shape.Name.starts_with("MainThread") {
			continue;
		}

		Shape_Rows.insert(
			Shape.Name.clone(),
			json!({
				"Corroborated": true,
				"Product": true,
				"Shape": Shape.Name.clone(),
				"State": "ProductTile",
				"Surface": format!("ExtHostRPC/{}", Shape.Name),
			}),
		);
	}

	let mut Canonical = String::new();

	for Row in Rows.values() {
		let Shape = Str(Row, "Shape");

		let Method = Str(Row, "Method");

		let Surface = format!("ExtHostRPC/{Shape}");

		Canonical.push_str(&format!(
			"{Surface}\t{Method}\tRelay\tRest:extHost.protocol:{Surface}/{Method}\n"
		));
	}

	let Protocol_Digest = Hosted::Digest::Bytes::Fn(Canonical.as_bytes());

	let LegacyWireTable: Map<String, Value> = Wire
		.LegacyWireRows
		.iter()
		.map(|Row| (Row.Key.to_string(), json!(Row.Wire)))
		.collect();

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

	let Authored_Ownership_Count = Ownership_Exceptions.len()
		+ Refresh_Routes.len()
		+ Raw_Method_Contracts.len();

	let Provenance = json!({
		"AmbiguousRawMethodCount": Raw_Method_Table
		.values()
		.filter(|Row| {
			Row.get("Ambiguous").and_then(Value::as_bool) == Some(true)
		})
		.count(),
		"AuthoredOwnershipExceptionCount": Authored_Ownership_Count,
		"AwaitRendererReplyCount": AwaitRendererCount,
		"ContractSchema": "Land.MainThreadOwnershipContract/1",
		"DriftPayloadRowCount": PayloadPolicy.iter().filter(|Row| Row.AllowOutOfRangeArguments).count(),
		"ExplicitSplitRowCount": SplitCount,
		"FactsPath": Constants::Facts,
		"LegacyWireRowCount": LegacyWireTable.len(),
		"MethodCount": Upstream.len(),
		"MountainOwnedRowCount": MountainCount,
		"PayloadRowCount": PayloadByMethod.len(),
		"PolicyPath": Policy::Path,
		"RawMethodContractCount": Raw_Method_Table.len(),
		"RefreshRouteCount": Refresh_Routes.len(),
		"ReplyRoutingRequiredCount": ReplyRoutingCount,
		"Schema": "Land.MainThreadProtocolTable/1",
		"ShapeCount": Upstream.values().map(|(Shape, _, _)| Shape.clone()).collect::<BBTreeSet<String>>().len(),
		"ShapeRowCount": Shape_Rows.len(),
		"StockOnlyRowCount": StockCount,
	});

	let mut DriftMethods: Vec<String> = PayloadPolicy
		.iter()
		.filter(|Row| Row.AllowOutOfRangeArguments)
		.map(|Row| Row.Method.to_string())
		.collect();

	DriftMethods.sort();

	Ok(Derived {
		Rows,
		Raw_Method_Table,
		Shape_Rows,
		Protocol_Digest,
		Provenance,
		Method_Table: MethodTable,
		Legacy_Payload_Aliases,
		Legacy_Wire_Table: LegacyWireTable,
		SCM_Surfaces: SCMSurfaces,
		Ambiguous_Names: AmbiguousNames,
		Drift_Methods: DriftMethods,
		Stock_Count: StockCount,
		Mountain_Count: MountainCount,
		Split_Count: SplitCount,
		Await_Renderer_Count: AwaitRendererCount,
		Reply_Routing_Count: ReplyRoutingCount,
		Authored_Ownership_Count,
		Store_Rows,
	})
}

fn Render(Derived: &Derived) -> String {
	let ProvenanceLine = format!(
		"export const MainThreadProtocolProvenance: MainThreadProtocolProvenanceRecord = {};",
		JSON(&Derived.Provenance)
	);

	let Pool = Build_Pool(Derived);

	// Row bodies are independent per method row; render them concurrently on
	// the shared Maintain pool and join in table order so the module bytes are
	// identical to a sequential pass.
	let Row_Entries: Vec<(&String, &Value)> = Derived.Rows.iter().collect();

	let RowsBody = ::Runtime::Pool::Ordered::Fn::Fn(&Row_Entries, |Entry| {
		let (_, Row) = *Entry;

		Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(format!(
			"\t{},",
			Method_Row_Positional(&Pool, Row)
		))
	})
	.unwrap_or_else(|_| {
		Row_Entries
			.iter()
			.map(|Entry| {
				let (_, Row) = *Entry;

				format!("\t{},", Method_Row_Positional(&Pool, Row))
			})
			.collect()
	})
	.join("\n");

	let RowsLine = [
		"type MainThreadMethodRowValues = readonly [",
		"\tShape: MainThreadPooledString,",
		"\tMethod: MainThreadPooledString,",
		"\tWire: MainThreadPooledString,",
		"\tOwner: MainThreadPooledString,",
		"\tReason: MainThreadPooledString,",
		"\tParameters: readonly (readonly [Name: MainThreadPooledString, Type: MainThreadPooledString, Optional: boolean, Rest: boolean])[],",
		"\tTypeNames: readonly MainThreadPooledString[],",
		"\tReturnType: MainThreadPooledString,",
		"\tReturnVoid: boolean,",
		"\tEvent: boolean,",
		"\tRegister: boolean,",
		"\tPayload: number,",
		"\tRawRelay: boolean,",
		"\tMountainForward: boolean,",
		"\tStockReply: MainThreadPooledString,",
		"\tMountainReply: MainThreadPooledString,",
		"\tRequiresReplyRouting: boolean,",
		"\tEventForwarding: MainThreadPooledString,",
		"\tRefresh: readonly [Feature: MainThreadPooledString, SkyChannel: MainThreadPooledString, MountainEffect: MainThreadPooledString] | null,",
		"\tSideEffect: MainThreadPooledString,",
		"\tProviderIDOwner: readonly [Key: MainThreadPooledString, MintedBy: MainThreadPooledString, Namespace: MainThreadPooledString] | null,",
		"\tObjectKey: MainThreadPooledString,",
		"\tGuard: number | null,",
		"\tOrigin: MainThreadPooledString,",
		"];",
		"",
		"const MainThreadMethodRowValues: readonly MainThreadMethodRowValues[] = [",
		RowsBody.as_str(),
		"];",
		"",
		"const DecodeMainThreadMethodRow = (Values: MainThreadMethodRowValues): [string, MainThreadMethodRow] => {",
		"\tconst [ShapeRef, MethodRef, WireRef, OwnerRef, ReasonRef, Parameters, TypeNames, ReturnTypeRef, ReturnVoid, Event, Register, PayloadIndex, RawRelay, MountainForward, StockReplyRef, MountainReplyRef, RequiresReplyRouting, EventForwardingRef, Refresh, SideEffectRef, ProviderIDOwner, ObjectKeyRef, Guard, OriginRef] = Values;",
		"",
		"\tconst Shape = DecodeMainThreadProtocolString(ShapeRef);",
		"",
		"\tconst Method = DecodeMainThreadProtocolString(MethodRef);",
		"",
		"\tconst Wire = DecodeMainThreadProtocolString(WireRef);",
		"",
		"\tconst Owner = DecodeMainThreadProtocolString(OwnerRef) as MainThreadOwner;",
		"",
		"\tconst Reason = DecodeMainThreadProtocolString(ReasonRef);",
		"",
		"\tconst ReturnType = DecodeMainThreadProtocolString(ReturnTypeRef);",
		"",
		"\tconst StockReply = DecodeMainThreadProtocolString(StockReplyRef) as MainThreadStockReply;",
		"",
		"\tconst MountainReply = DecodeMainThreadProtocolString(MountainReplyRef) as MainThreadMountainReply;",
		"",
		"\tconst EventForwarding = DecodeMainThreadProtocolString(EventForwardingRef) as MainThreadEventForwarding;",
		"",
		"\tconst SideEffect = DecodeMainThreadProtocolString(SideEffectRef) as MainThreadSideEffect;",
		"",
		"\tconst ObjectKey = DecodeMainThreadProtocolString(ObjectKeyRef);",
		"",
		"\tconst Origin = DecodeMainThreadProtocolString(OriginRef) as MainThreadOrigin;",
		"",
		"\treturn [",
		"\t\t`${Shape}/${Method}`,",
		"\t\t{",
		"\t\t\tShape,",
		"\t\t\tMethod,",
		"\t\t\tWire,",
		"\t\t\tOwner,",
		"\t\t\tReason,",
		"\t\t\tParameters: Parameters.map(([Name, Type, Optional, Rest]) => ({ Name: DecodeMainThreadProtocolString(Name), Type: DecodeMainThreadProtocolString(Type), Optional, Rest })),",
		"\t\t\tTypeNames: TypeNames.map((Each) => DecodeMainThreadProtocolString(Each)),",
		"\t\t\tReturnType,",
		"\t\t\tReturnVoid,",
		"\t\t\tEvent,",
		"\t\t\tRegister,",
		"\t\t\tPayload: DecodeMainThreadPayload(PayloadIndex),",
		"\t\t\tRawRelay,",
		"\t\t\tMountainForward,",
		"\t\t\tStockReply,",
		"\t\t\tMountainReply,",
		"\t\t\tRequiresReplyRouting,",
		"\t\t\tEventForwarding,",
		"\t\t\tRefresh: DecodeMainThreadRefreshRoute(Refresh),",
		"\t\t\tSideEffect,",
		"\t\t\tProviderIDOwner: DecodeMainThreadProviderIDOwner(ProviderIDOwner),",
		"\t\t\tObjectKey,",
		"\t\t\tGuard: DecodeMainThreadGuard(Guard),",
		"\t\t\tOrigin,",
		"\t\t},",
		"\t];",
		"};",
		"",
		"export const MainThreadMethodRows: Readonly<Record<string, MainThreadMethodRow>> = Object.fromEntries(MainThreadMethodRowValues.map(DecodeMainThreadMethodRow));",
	]
	.join("\n");

	let Contract_Entries: Vec<(&String, &Value)> =
		Derived.Raw_Method_Table.iter().collect();

	let ContractsBody =
		::Runtime::Pool::Ordered::Fn::Fn(&Contract_Entries, |Entry| {
			let (Key, Value) = *Entry;

			Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				format!("\t{},", Raw_Contract_Positional(&Pool, Key, Value)),
			)
		})
		.unwrap_or_else(|_| {
			Contract_Entries
				.iter()
				.map(|Entry| {
					let (Key, Value) = *Entry;

					format!("\t{},", Raw_Contract_Positional(&Pool, Key, Value))
				})
				.collect()
		})
		.join("\n");

	let RawContractsLine = [
		"type MainThreadRawMethodContractValues = readonly [",
		"\tKey: MainThreadPooledString,",
		"\tOwner: MainThreadPooledString,",
		"\tShapes: readonly MainThreadPooledString[],",
		"\tAmbiguous: boolean,",
		"\tRawRelay: boolean,",
		"\tMountainForward: boolean,",
		"\tStockReply: MainThreadPooledString,",
		"\tMountainReply: MainThreadPooledString,",
		"\tRequiresReplyRouting: boolean,",
		"\tEventForwarding: MainThreadPooledString,",
		"\tSideEffect: MainThreadPooledString,",
		"\tGuard: number | null,",
		"\tOrigin: MainThreadPooledString,",
		"\tReason: MainThreadPooledString,",
		"];",
		"",
		"const MainThreadRawMethodContractValues: readonly MainThreadRawMethodContractValues[] = [",
		ContractsBody.as_str(),
		"];",
		"",
		"const DecodeMainThreadRawMethodContract = (Values: MainThreadRawMethodContractValues): [string, MainThreadRawMethodContract] => {",
		"\tconst [KeyRef, OwnerRef, Shapes, Ambiguous, RawRelay, MountainForward, StockReplyRef, MountainReplyRef, RequiresReplyRouting, EventForwardingRef, SideEffectRef, Guard, OriginRef, ReasonRef] = Values;",
		"",
		"\treturn [",
		"\t\tDecodeMainThreadProtocolString(KeyRef),",
		"\t\t{",
		"\t\t\tOwner: DecodeMainThreadProtocolString(OwnerRef) as MainThreadOwner,",
		"\t\t\tShapes: Shapes.map((Each) => DecodeMainThreadProtocolString(Each)),",
		"\t\t\tAmbiguous,",
		"\t\t\tRawRelay,",
		"\t\t\tMountainForward,",
		"\t\t\tStockReply: DecodeMainThreadProtocolString(StockReplyRef) as MainThreadStockReply,",
		"\t\t\tMountainReply: DecodeMainThreadProtocolString(MountainReplyRef) as MainThreadMountainReply,",
		"\t\t\tRequiresReplyRouting,",
		"\t\t\tEventForwarding: DecodeMainThreadProtocolString(EventForwardingRef) as MainThreadEventForwarding,",
		"\t\t\tSideEffect: DecodeMainThreadProtocolString(SideEffectRef) as MainThreadSideEffect,",
		"\t\t\tGuard: DecodeMainThreadGuard(Guard),",
		"\t\t\tOrigin: DecodeMainThreadProtocolString(OriginRef) as MainThreadOrigin,",
		"\t\t\tReason: DecodeMainThreadProtocolString(ReasonRef),",
		"\t\t},",
		"\t];",
		"};",
		"",
		"export const MainThreadRawMethodContracts: Readonly<Record<string, MainThreadRawMethodContract>> = Object.fromEntries(MainThreadRawMethodContractValues.map(DecodeMainThreadRawMethodContract));",
	]
	.join("\n");

	let MethodTableLine = format!(
		"export const MainThreadMethodTable: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(
			Derived
				.Method_Table
				.iter()
				.map(|(Key, Wire)| (Key.clone(), json!(Wire)))
				.collect()
		))
	);

	let LegacyPayloadAliasesLine = format!(
		"const MainThreadLegacyPayloadAliases: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(
			Derived
				.Legacy_Payload_Aliases
				.iter()
				.map(|(Method, AliasOf)| {
					(Method.clone(), Value::String(AliasOf.clone()))
				})
				.collect()
		))
	);

	let ParameterShapesLine = [
		"export const MainThreadParameterShapes: Readonly<Record<string, readonly MainThreadParameterShape[]>> =",

		"\tObject.fromEntries(",

		"\t\tObject.entries(MainThreadMethodRows).map(",

		"\t\t\t([Key, Row]): [string, readonly MainThreadParameterShape[]] => [Key, Row.Parameters],",

		"\t\t),",

		"\t);",
	]
	.join("\n");

	let PayloadLine = [
		"const MainThreadPayloadMethods = new Set<string>();",

		"",

		"const MainThreadPayloadEntries: Array<[string, MainThreadPayloadMapping]> = [];",

		"",

		"for (const Row of Object.values(MainThreadMethodRows)) {",

		"\tif (MainThreadPayloadMethods.has(Row.Method)) continue;",

		"",

		"\tMainThreadPayloadMethods.add(Row.Method);",

		"",

		"\tMainThreadPayloadEntries.push([Row.Method, Row.Payload]);",

		"}",

		"",

		"for (const [Method, AliasOf] of Object.entries(MainThreadLegacyPayloadAliases)) {",

		"\tconst Row = MainThreadMethodRows[AliasOf];",

		"",

		"\tif (!Row) {",

		"\t\tthrow new Error(`MainThread legacy payload alias ${AliasOf} has no method row`);",

		"\t}",

		"",

		"\tMainThreadPayloadEntries.push([Method, Row.Payload]);",

		"}",

		"",

		"export const MainThreadPayloadByMethod: Readonly<Record<string, MainThreadPayloadMapping>> =",

		"\tObject.fromEntries(MainThreadPayloadEntries);",
	]
	.join("\n");

	let LegacyLine = format!(
		"export const MainThreadLegacyWireRows: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(Derived.Legacy_Wire_Table.clone()))
	);

	let SCMLine = format!(
		"export const MainThreadSCMSurfaces: readonly string[] = {};",
		JSON(&Value::Array(
			Derived.SCM_Surfaces.iter().cloned().map(Value::String).collect()
		))
	);

	let AmbiguousLine = format!(
		"export const MainThreadAmbiguousNames: readonly string[] = {};",
		JSON(&Value::Array(
			Derived
				.Ambiguous_Names
				.iter()
				.cloned()
				.map(Value::String)
				.collect()
		))
	);

	let DriftMethodsLine = format!(
		"export const MainThreadPayloadDriftMethods: readonly string[] = {};",
		JSON(&Value::Array(
			Derived.Drift_Methods.iter().cloned().map(Value::String).collect()
		))
	);

	let OwnershipCounts = format!(
		"// Ownership counts: StockRenderer={} Mountain={} Split={} AwaitRenderer={} ReplyRoutingRequired={} AuthoredOwnershipExceptions={}",
		Derived.Stock_Count,
		Derived.Mountain_Count,
		Derived.Split_Count,
		Derived.Await_Renderer_Count,
		Derived.Reply_Routing_Count,
		Derived.Authored_Ownership_Count
	);

	let ShapeRowsLine = [
		format!(
			"export const MainThreadShapeRows: Readonly<Record<string, MainThreadShapeRow>> = {};",

			JSON(&Value::Object(Derived.Shape_Rows.clone()))
		),

		String::new(),

		format!(
			"export const MainThreadProtocolDigest: string = {};",

			JSON(&Value::String(Derived.Protocol_Digest.clone()))
		),
	]
	.join("\n");

	let PoolLine = Pool_Line(&Pool);

	let Header = [
		"// Run: Maintain Codegen MainThreadProtocol",
		"// Check: Maintain Codegen MainThreadProtocol --Check",
		"//",
		"// Source facts: Target/Knowledge.redb#Upstream.VSCodeProtocol (parsed extHost.protocol.ts)",
		"// Ownership contract derived from stock MainThread customers under Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts plus explicit authored Ownership exceptions (no catch-all Split)",
		"// Authored policy: Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs (typed wire, payload and minimal non-inferable ownership exceptions)",
		OwnershipCounts.as_str(),
		"//",
		"// Every upstream MainThread*Shape method has one row here: wire name, explicit ownership",
		"// contract, parameter shape and declarative payload mapping. Do not add hand",
		"// rows to this file; edit the authored policy and regenerate.",
		"// MainThreadParameterShapes and MainThreadPayloadByMethod are derived at load from these rows.",
		"// MainThreadShapeRows carries every upstream MainThread* shape (including the three method-less shapes);",
		"// MainThreadProtocolDigest is the SHA-256 over the canonical MainContext method rows.",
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
		"export interface MainThreadProviderIDOwner {",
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
		"\treadonly ProviderIDOwner: MainThreadProviderIDOwner | null;",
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
		"export interface MainThreadShapeRow {",
		"\treadonly Corroborated: boolean;",
		"\treadonly Product: boolean;",
		"\treadonly Shape: string;",
		"\treadonly State: string;",
		"\treadonly Surface: string;",
		"}",
		"",
		"export interface MainThreadProtocolProvenanceRecord {",
		"\treadonly Schema: string;",
		"\treadonly ContractSchema: string;",
		"\treadonly FactsPath: string;",
		"\treadonly PolicyPath: string;",
		"\treadonly ShapeCount: number;",
		"\treadonly ShapeRowCount: number;",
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
		PoolLine.as_str(),
		"",
		RowsLine.as_str(),
		"",
		RawContractsLine.as_str(),
		"",
		ShapeRowsLine.as_str(),
		"",
		MethodTableLine.as_str(),
		"",
		LegacyPayloadAliasesLine.as_str(),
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
		DriftMethodsLine.as_str(),
		"",
	];

	Header.join("\n")
}

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Parameter_Text(
	Name: &str,
	Type: &str,
	Optional: bool,
	Rest: bool,
) -> String {
	let mut Text = String::new();

	if Rest {
		Text.push_str("...");
	}

	Text.push_str(Name);

	Text.push(':');

	Text.push_str(ErrorResultType);

	if Optional {
		Text.push('?');
	}

	Text
}

fn Is_Async(ReturnType: &str, ReturnOptionalThenable: bool) -> bool {
	ReturnOptionalThenable
		|| ReturnType.starts_with("Promise")
		|| ReturnType.starts_with("Thenable")
}

fn Payload_Text(Payload: &Value) -> String {
	let Kind = Str(Payload, "Kind");

	match Kind.as_str() {
		"Object" => {
			let mut Entries: Vec<String> = Payload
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
	Key: &str,

	Shape: &str,

	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,

	Wire: &str,

	Owner: &str,

	Reason: &str,

	Parameters: &[Value],

	Payload: &Value,

	Contract: &Value,

	Source_Digest: &str,
) -> Store::Derived::Row::DerivedRowType {
	let ParameterShape: Vec<String> = Parameters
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

	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,

		Key: Key.to_string(),

		Values: vec![
			Column(
				"Direction",
				Store::Derived::Value::DerivedValueEnum::Text(
					Constants::Direction.to_string(),
				),
			),
			Column(
				"Request",
				Store::Derived::Value::DerivedValueEnum::Text(Wire.to_string()),
			),
			Column(
				"Response",
				Store::Derived::Value::DerivedValueEnum::Text(
					ReturnType.to_string(),
				),
			),
			Column(
				"ParameterShape",
				Store::Derived::Value::DerivedValueEnum::TextList(
					ParameterShape,
				),
			),
			Column(
				"Owner",
				Store::Derived::Value::DerivedValueEnum::Text(
					Owner.to_string(),
				),
			),
			Column(
				"Policy",
				Store::Derived::Value::DerivedValueEnum::Text(
					Reason.to_string(),
				),
			),
			Column(
				"Async",
				Store::Derived::Value::DerivedValueEnum::Flag(Is_Async(
					ReturnType,
					ReturnOptionalThenable,
				)),
			),
			Column(
				"Channels",
				Store::Derived::Value::DerivedValueEnum::TextList(Channels),
			),
			Column(
				"Shape",
				Store::Derived::Value::DerivedValueEnum::Text(
					Shape.to_string(),
				),
			),
			Column(
				"Method",
				Store::Derived::Value::DerivedValueEnum::Text(
					Method.to_string(),
				),
			),
			Column(
				"Wire",
				Store::Derived::Value::DerivedValueEnum::Text(Wire.to_string()),
			),
			Column(
				"TypeNames",
				Store::Derived::Value::DerivedValueEnum::TextList(
					Fact.ParamTypes.clone(),
				),
			),
			Column(
				"ReturnVoid",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.ReturnVoid),
			),
			Column(
				"Event",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.Event),
			),
			Column(
				"Register",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.Register),
			),
			Column(
				"Payload",
				Store::Derived::Value::DerivedValueEnum::Text(Payload_Text(
					Payload,
				)),
			),
			Column(
				"RawRelay",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("RawRelay")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"MountainForward",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("MountainForward")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"StockReply",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"StockReply",
				)),
			),
			Column(
				"MountainReply",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"MountainReply",
				)),
			),
			Column(
				"RequiresReplyRouting",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("RequiresReplyRouting")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"EventForwarding",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"EventForwarding",
				)),
			),
			Column(
				"Refresh",
				Store::Derived::Value::DerivedValueEnum::Text(Refresh_Text(
					Contract.get("Refresh"),
				)),
			),
			Column(
				"SideEffect",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"SideEffect",
				)),
			),
			Column(
				"ProviderIDOwner",
				Store::Derived::Value::DerivedValueEnum::Text(Provider_Text(
					Contract.get("ProviderIDOwner"),
				)),
			),
			Column(
				"ObjectKey",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"ObjectKey",
				)),
			),
			Column(
				"Guard",
				Store::Derived::Value::DerivedValueEnum::Text(Guard_Text(
					Contract.get("Guard"),
				)),
			),
			Column(
				"Origin",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract, "Origin",
				)),
			),
		],

		Provenance: Constants::Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

fn Refresh_Text(Refresh: Option<&Value>) -> String {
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

fn Provider_Text(Provider: Option<&Value>) -> String {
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

fn Guard_Text(Guard: Option<&Value>) -> String {
	match Guard {
		Some(Guard) if !Guard.is_null() => {
			format!("{}|{}", Str(Guard, "Condition"), Str(Guard, "YieldTo"),)
		},

		_ => String::new(),
	}
}

/// Publish typed MainThreadProtocol rows to an explicit store path.
pub fn Publish_To(
	StorePath: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<usize, String> {
	Store::Derived::Publish::Fn(StorePath, Rows)
}

/// Publish typed MainThreadProtocol rows to the shared derived store.
pub fn Publish(
	StorePath: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<usize, String> {
	Publish_To(StorePath, Rows)
}

#[derive(Clone, Debug)]
struct StockCustomer {
	File: String,

	Class: String,

	Methods: BBTreeSet<String>,
}

fn MatchBrace(Text: &str, Start: usize) -> Option<usize> {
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

fn ExtractClassMethods(Body: &str) -> BBTreeSet<String> {
	let mut Methods = BBTreeSet::new();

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
			.find(|Character: char| {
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
	LandRoot: &Path,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Upstream: &BBTreeMap<
		String,
		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),
	>,
) -> Result<BBTreeMap<String, Vec<StockCustomer>>, String> {
	let Directory = LandRoot.join(Constants::StockRoot);

	let Entries = std::fs::read_dir(&Directory).map_err(|Why| {
		format!(
			"main-thread protocol: stock customer directory {} not readable: {Why}",
			Constants::StockRoot
		)
	})?;

	let mut Files: Vec<std::path::PathBuf> = Vec::new();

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

	let mut ByShape: BBTreeMap<String, Vec<StockCustomer>> = BBTreeMap::new();

	for Path in Files {
		let Text = Hosted::Scan::File::Text(&Path).map_err(|Why| {
			format!(
				"main-thread protocol: stock customer {} not readable: {Why}",
				Path.display()
			)
		})?;

		let Text = Text.as_ref();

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

				let mut ShapeTokens: Vec<String> = Vec::new();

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
						let mut Registered: BBTreeSet<String> = BBTreeSet::new();

						Registered.insert(Shape.clone());

						for Base in Heritage_Chain(Facts, &Shape) {
							Registered.insert(Base);
						}

						for Registered_Shape in Registered {
							ByShape.entry(Registered_Shape).or_default().push(
								StockCustomer {
									File: File.clone(),

									Class: Class.clone(),

									Methods: Methods.clone(),
								},
							);
						}
					}
				}
			}

			Search = End + 1;
		}
	}

	let mut ShapeMethods: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		ShapeMethods.entry(Shape.clone()).or_default().insert(Method.clone());
	}

	for (Shape, Methods) in ShapeMethods {
		if let Some(Customers) = ByShape.get(&Shape) {
			let Heritage = Heritage_Chain(Facts, &Shape);

			for Method in Methods {
				let Direct = Customers
					.iter()
					.any(|Customer| Customer.Methods.contains(&Method));

				let Inherited = Heritage.iter().any(|Base| {
					ByShape.get(Base).is_some_and(|Base_Customers| {
						Base_Customers
							.iter()
							.any(|Customer| Customer.Methods.contains(&Method))
					})
				});

				if !Direct && !Inherited {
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

fn JSON_Row(Value: &Value) -> String {
	serde_json::to_string(Value).unwrap_or_default()
}

fn Row_Field(Row: &Value, Name: &str) -> String {
	JSON_Row(Row.get(Name).unwrap_or(&Value::Null))
}

struct Pool {
	Strings: Vec<String>,

	String_Index: BBTreeMap<String, usize>,

	Payloads: Vec<Value>,

	Payload_Index: BBTreeMap<String, usize>,

	Guards: Vec<Value>,

	Guard_Index: BBTreeMap<String, usize>,
}

fn Add_String_Count(Counts: &mut BBTreeMap<String, usize>, Text: &str) {
	*Counts.entry(Text.to_string()).or_insert(0) += 1;
}

fn Count_Row_Strings(
	Counts: &mut BBTreeMap<String, usize>,

	Row: &Value,

	Names: &[&str],
) {
	for Name in Names {
		if let Some(Text) = Row.get(*Name).and_then(Value::as_str) {
			Add_String_Count(Counts, Text);
		}
	}
}

fn Count_Array_Strings(
	Counts: &mut BBTreeMap<String, usize>,

	Row: &Value,

	Name: &str,
) {
	if let Some(Items) = Row.get(Name).and_then(Value::as_array) {
		for Item in Items {
			if let Some(Text) = Item.as_str() {
				Add_String_Count(Counts, Text);
			}
		}
	}
}

fn Count_Parameter_Strings(Counts: &mut BBTreeMap<String, usize>, Row: &Value) {
	if let Some(Parameters) = Row.get("Parameters").and_then(Value::as_array) {
		for Parameter in Parameters {
			Count_Row_Strings(Counts, Parameter, &["Name", "Type"]);
		}
	}
}

fn Count_Object_Strings(
	Counts: &mut BBTreeMap<String, usize>,

	Row: &Value,

	Field: &str,

	Names: &[&str],
) {
	if let Some(Value) = Row.get(Field).filter(|Each| Each.is_object()) {
		Count_Row_Strings(Counts, Value, Names);
	}
}

fn Build_Pool(Derived: &Derived) -> Pool {
	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Payloads: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut Guards: BBTreeMap<String, Value> = BBTreeMap::new();

	for (_, Row) in &Derived.Rows {
		Count_Row_Strings(
			&mut Counts,
			Row,
			&[
				"Shape",
				"Method",
				"Wire",
				"Owner",
				"Reason",
				"ReturnType",
				"StockReply",
				"MountainReply",
				"EventForwarding",
				"SideEffect",
				"ObjectKey",
				"Origin",
			],
		);

		Count_Array_Strings(&mut Counts, Row, "TypeNames");

		Count_Parameter_Strings(&mut Counts, Row);

		Count_Object_Strings(
			&mut Counts,
			Row,
			"ProviderIDOwner",
			&["Key", "MintedBy", "Namespace"],
		);

		Count_Object_Strings(
			&mut Counts,
			Row,
			"Refresh",
			&["Feature", "SkyChannel", "MountainEffect"],
		);

		if let Some(Payload) = Row.get("Payload") {
			Payloads.insert(JSON_Row(Payload), Payload.clone());
		}

		if let Some(Guard) = Row.get("Guard").filter(|Each| Each.is_object()) {
			Guards.insert(JSON_Row(Guard), Guard.clone());
		}
	}

	for (Key, Row) in &Derived.Raw_Method_Table {
		Add_String_Count(&mut Counts, Key);

		Count_Row_Strings(
			&mut Counts,
			Row,
			&[
				"Owner",
				"StockReply",
				"MountainReply",
				"EventForwarding",
				"SideEffect",
				"Origin",
				"Reason",
			],
		);

		Count_Array_Strings(&mut Counts, Row, "Shapes");

		if let Some(Guard) = Row.get("Guard").filter(|Each| Each.is_object()) {
			Guards.insert(JSON_Row(Guard), Guard.clone());
		}
	}

	let Strings: Vec<String> = Counts
		.into_iter()
		.filter(|(_, Count)| *Count >= 2)
		.map(|(Text, _)| Text)
		.collect();

	let String_Index: BBTreeMap<String, usize> = Strings
		.iter()
		.enumerate()
		.map(|(Index, Text)| (Text.clone(), Index))
		.collect();

	let Payloads: Vec<Value> = Payloads.into_values().collect();

	let Payload_Index: BBTreeMap<String, usize> = Payloads
		.iter()
		.enumerate()
		.map(|(Index, Payload)| (JSON_Row(Payload), Index))
		.collect();

	let Guards: Vec<Value> = Guards.into_values().collect();

	let Guard_Index: BBTreeMap<String, usize> = Guards
		.iter()
		.enumerate()
		.map(|(Index, Guard)| (JSON_Row(Guard), Index))
		.collect();

	Pool { Strings, String_Index, Payloads, Payload_Index, Guards, Guard_Index }
}

fn String_Ref(Pool: &Pool, Text: &str) -> String {
	match Pool.String_Index.get(Text) {
		Some(Index) => Index.to_string(),

		None => JSON_Row(&Value::String(Text.to_string())),
	}
}

fn Row_String_Ref(Pool: &Pool, Row: &Value, Name: &str) -> String {
	match Row.get(Name) {
		Some(Value::String(Text)) => String_Ref(Pool, Text),

		Some(Other) => JSON_Row(Other),

		None => JSON_Row(&Value::Null),
	}
}

fn String_Array_Positional(Pool: &Pool, Row: &Value, Name: &str) -> String {
	let mut Items: Vec<String> = Vec::new();

	if let Some(Values) = Row.get(Name).and_then(Value::as_array) {
		for Value in Values {
			match Value.as_str() {
				Some(Text) => Items.push(String_Ref(Pool, Text)),

				None => Items.push(JSON_Row(Value)),
			}
		}
	}

	format!("[{}]", Items.join(","))
}

fn Parameters_Positional(Pool: &Pool, Value: &Value) -> String {
	let mut Items: Vec<String> = Vec::new();

	if let Some(Parameters) = Value.as_array() {
		for Parameter in Parameters {
			Items.push(format!(
				"[{},{},{},{}]",
				Row_String_Ref(Pool, Parameter, "Name"),
				Row_String_Ref(Pool, Parameter, "Type"),
				Row_Field(Parameter, "Optional"),
				Row_Field(Parameter, "Rest"),
			));
		}
	}

	format!("[{}]", Items.join(","))
}

fn Payload_Positional(Pool: &Pool, Row: &Value) -> String {
	let Key = Row.get("Payload").map(JSON_Row).unwrap_or_default();

	Pool.Payload_Index
		.get(&Key)
		.map(|Index| Index.to_string())
		.unwrap_or_else(|| String::from("null"))
}

fn Guard_Positional(Pool: &Pool, Row: &Value) -> String {
	match Row.get("Guard") {
		None => String::from("null"),

		Some(Guard) => {
			if Guard.is_null() {
				String::from("null")
			} else {
				let Key = JSON_Row(Guard);

				Pool.Guard_Index
					.get(&Key)
					.map(|Index| Index.to_string())
					.unwrap_or_else(|| String::from("null"))
			}
		},
	}
}

fn Provider_Positional(Pool: &Pool, Row: &Value) -> String {
	match Row.get("ProviderIDOwner") {
		None => String::from("null"),

		Some(Provider) => {
			if Provider.is_null() {
				String::from("null")
			} else if Provider.is_object() {
				format!(
					"[{},{},{}]",
					Row_String_Ref(Pool, Provider, "Key"),
					Row_String_Ref(Pool, Provider, "MintedBy"),
					Row_String_Ref(Pool, Provider, "Namespace"),
				)
			} else {
				JSON_Row(Provider)
			}
		},
	}
}

fn Refresh_Positional(Pool: &Pool, Row: &Value) -> String {
	match Row.get("Refresh") {
		None => String::from("null"),

		Some(Refresh) => {
			if Refresh.is_null() {
				String::from("null")
			} else if Refresh.is_object() {
				format!(
					"[{},{},{}]",
					Row_String_Ref(Pool, Refresh, "Feature"),
					Row_String_Ref(Pool, Refresh, "SkyChannel"),
					Row_String_Ref(Pool, Refresh, "MountainEffect"),
				)
			} else {
				JSON_Row(Refresh)
			}
		},
	}
}

fn Method_Row_Positional(Pool: &Pool, Row: &Value) -> String {
	let Fields = [
		Row_String_Ref(Pool, Row, "Shape"),
		Row_String_Ref(Pool, Row, "Method"),
		Row_String_Ref(Pool, Row, "Wire"),
		Row_String_Ref(Pool, Row, "Owner"),
		Row_String_Ref(Pool, Row, "Reason"),
		Parameters_Positional(
			Pool,
			Row.get("Parameters").unwrap_or(&Value::Null),
		),
		String_Array_Positional(Pool, Row, "TypeNames"),
		Row_String_Ref(Pool, Row, "ReturnType"),
		Row_Field(Row, "ReturnVoid"),
		Row_Field(Row, "Event"),
		Row_Field(Row, "Register"),
		Payload_Positional(Pool, Row),
		Row_Field(Row, "RawRelay"),
		Row_Field(Row, "MountainForward"),
		Row_String_Ref(Pool, Row, "StockReply"),
		Row_String_Ref(Pool, Row, "MountainReply"),
		Row_Field(Row, "RequiresReplyRouting"),
		Row_String_Ref(Pool, Row, "EventForwarding"),
		Refresh_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "SideEffect"),
		Provider_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "ObjectKey"),
		Guard_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "Origin"),
	];

	format!("[{}]", Fields.join(","))
}

fn Raw_Contract_Positional(Pool: &Pool, Key: &str, Row: &Value) -> String {
	let Fields = [
		String_Ref(Pool, Key),
		Row_String_Ref(Pool, Row, "Owner"),
		String_Array_Positional(Pool, Row, "Shapes"),
		Row_Field(Row, "Ambiguous"),
		Row_Field(Row, "RawRelay"),
		Row_Field(Row, "MountainForward"),
		Row_String_Ref(Pool, Row, "StockReply"),
		Row_String_Ref(Pool, Row, "MountainReply"),
		Row_Field(Row, "RequiresReplyRouting"),
		Row_String_Ref(Pool, Row, "EventForwarding"),
		Row_String_Ref(Pool, Row, "SideEffect"),
		Guard_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "Origin"),
		Row_String_Ref(Pool, Row, "Reason"),
	];

	format!("[{}]", Fields.join(","))
}

fn Pool_Line(Pool: &Pool) -> String {
	let Strings = Pool
		.Strings
		.iter()
		.map(|Text| format!("\t{},", JSON_Row(&Value::String(Text.clone()))))
		.collect::<Vec<String>>()
		.join("\n");

	let Payloads = Pool
		.Payloads
		.iter()
		.map(|Payload| format!("\t{},", JSON_Row(Payload)))
		.collect::<Vec<String>>()
		.join("\n");

	let Guards = Pool
		.Guards
		.iter()
		.map(|Guard| format!("\t{},", JSON_Row(Guard)))
		.collect::<Vec<String>>()
		.join("\n");

	[
		"type MainThreadPooledString = string | number;",
		"",
		"const MainThreadProtocolStringPool: readonly string[] = [",
		Strings.as_str(),
		"];",
		"",
		"const DecodeMainThreadProtocolString = (Value: MainThreadPooledString): string =>",
		"\ttypeof Value === \"number\" ? MainThreadProtocolStringPool[Value]! : Value;",
		"",
		"const MainThreadProtocolPayloadPool: readonly MainThreadPayloadMapping[] = [",
		Payloads.as_str(),
		"];",
		"",
		"const DecodeMainThreadPayload = (Value: number): MainThreadPayloadMapping => {",
		"\tconst Payload = MainThreadProtocolPayloadPool[Value]!;",
		"",
		"\tif (Payload.Kind === \"Object\") {",
		"\t\treturn { ...Payload, Fields: { ...Payload.Fields } };",
		"\t}",
		"",
		"\treturn { ...Payload } as MainThreadPayloadMapping;",
		"};",
		"",
		"const MainThreadProtocolGuardPool: readonly MainThreadGuard[] = [",
		Guards.as_str(),
		"];",
		"",
		"const DecodeMainThreadGuard = (Value: number | null): MainThreadGuard | null =>",
		"\tValue === null ? null : { Condition: MainThreadProtocolGuardPool[Value]!.Condition, YieldTo: MainThreadProtocolGuardPool[Value]!.YieldTo };",
		"",
		"const DecodeMainThreadProviderIDOwner = (",
		"\tValue: readonly [Key: MainThreadPooledString, MintedBy: MainThreadPooledString, Namespace: MainThreadPooledString] | null,",
		"): MainThreadProviderIDOwner | null =>",
		"\tValue === null",
		"\t\t? null",
		"\t\t: {",
		"\t\t\tKey: DecodeMainThreadProtocolString(Value[0]),",
		"\t\t\tMintedBy: DecodeMainThreadProtocolString(Value[1]) as MainThreadProviderIDOwner[\"MintedBy\"],",
		"\t\t\tNamespace: DecodeMainThreadProtocolString(Value[2]),",
		"\t\t};",
		"",
		"const DecodeMainThreadRefreshRoute = (",
		"\tValue: readonly [Feature: MainThreadPooledString, SkyChannel: MainThreadPooledString, MountainEffect: MainThreadPooledString] | null,",
		"): MainThreadRefreshRoute | null =>",
		"\tValue === null",
		"\t\t? null",
		"\t\t: {",
		"\t\t\tFeature: DecodeMainThreadProtocolString(Value[0]),",
		"\t\t\tMountainEffect: DecodeMainThreadProtocolString(Value[2]),",
		"\t\t\tSkyChannel: DecodeMainThreadProtocolString(Value[1]),",
		"\t\t};",
	]
	.join("\n")
}

fn JSON(Value: &Value) -> String {
	let mut Bytes: Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Bytes,
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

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
			Owner: "MainThreadSampleShape".to_string(),

			OwnerKind: "Shape".to_string(),

			Method: "$sample".to_string(),

			Channel: "MainThreadSample".to_string(),

			Params: vec![
				Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
					Name: "values".to_string(),

					Type: "string[]".to_string(),

					Optional: false,

					Rest: true,
				},
				Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
					Name: "count".to_string(),

					Type: "number".to_string(),

					Optional: true,

					Rest: false,
				},
			],

			ParamTypes: vec!["SampleType".to_string()],

			Return: "Promise<number>".to_string(),

			ReturnNames: vec!["Promise".to_string()],

			ReturnOptionalThenable: true,

			ReturnVoid: false,

			TypeParams: Vec::new(),

			Event: false,

			Register: false,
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
			"ProviderIDOwner": null,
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

		assert_eq!(
			Row.Kind,
			Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol
		);

		assert_eq!(Row.Key, "MainThreadSampleShape/$sample");

		assert_eq!(Row.Provenance, "Maintain.Codegen.MainThreadProtocol");

		let Column = |Name: &str| {
			Row.Values
				.iter()
				.find(|Each| Each.Name == Name)
				.map(|Each| Each.Value.clone())
		};

		assert_eq!(
			Column("Direction"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"ExtHostToMainThread".into()
			))
		);

		assert_eq!(
			Column("Request"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"sample".into()
			))
		);

		assert_eq!(
			Column("Response"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"Promise<number>".into()
			))
		);

		assert_eq!(
			Column("ParameterShape"),
			Some(Store::Derived::Value::DerivedValueEnum::TextList(vec![
				"...values:string[]".into(),
				"count:number?".into(),
			]))
		);

		assert_eq!(
			Column("Owner"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"StockRenderer".into()
			))
		);

		assert_eq!(
			Column("Async"),
			Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
		);

		assert_eq!(
			Column("Channels"),
			Some(Store::Derived::Value::DerivedValueEnum::TextList(vec![
				"MainThreadSample".into()
			]))
		);

		assert_eq!(
			Column("Payload"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"Object:Count=1".into()
			))
		);

		assert_eq!(
			Column("RawRelay"),
			Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
		);

		assert_eq!(
			Column("MountainForward"),
			Some(Store::Derived::Value::DerivedValueEnum::Flag(false))
		);

		assert_eq!(
			Column("StockReply"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"AwaitRenderer".into()
			))
		);

		assert_eq!(
			Column("MountainReply"),
			Some(Store::Derived::Value::DerivedValueEnum::Text("None".into()))
		);

		assert_eq!(
			Column("RequiresReplyRouting"),
			Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
		);

		assert_eq!(
			Column("Guard"),
			Some(Store::Derived::Value::DerivedValueEnum::Text(
				"NativeExtensionHostRPC|Stock".into()
			))
		);

		let Bytes = Store::Derived::Codec::Encode(&Row).expect("encode row");

		assert_eq!(
			Store::Derived::Codec::Decode(&Bytes).expect("decode row"),
			Row
		);
	}

	#[test]
	fn Contract_Rejects_Implicit_Both_Paths_And_Implicit_Split() {
		let mut Errors = Vec::new();

		Validate_Contract(
			"MainThreadSampleShape/$sample",
			&json!({
				"Event": false,
				"EventForwarding": "None",
				"Guard": {"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"},
				"Method": "$sample",
				"MountainForward": true,
				"MountainReply": "RelayResult",
				"ObjectKey": "sample",
				"Origin": "ExtHost",
				"Owner": "StockRenderer",
				"ProviderIDOwner": null,
				"RawRelay": true,
				"Refresh": null,
				"Register": false,
				"RequiresReplyRouting": true,
				"ReturnVoid": false,
				"SideEffect": "StockOnly",
				"StockReply": "AwaitRenderer",
			}),
			&mut Errors,
		);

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

		Validate_Contract(
			"MainThreadSampleShape/$sample",
			&json!({
				"Event": false,
				"EventForwarding": "None",
				"Guard": null,
				"Method": "$sample",
				"MountainForward": true,
				"MountainReply": "RelayResult",
				"ObjectKey": "sample",
				"Origin": "ExtHost",
				"Owner": "Split",
				"ProviderIDOwner": null,
				"RawRelay": true,
				"Refresh": null,
				"Register": false,
				"RequiresReplyRouting": true,
				"ReturnVoid": false,
				"SideEffect": "StockOnly",
				"StockReply": "None",
			}),
			&mut Errors,
		);

		assert!(Errors.iter().any(|Each| {
			Each.contains(
				"Split requires RawRelay, MountainForward and SideEffect NonOverlapping",
			)
		}));
	}

	#[test]
	fn Contract_Accepts_Explicit_Non_Overlapping_Split() {
		let mut Errors = Vec::new();

		Validate_Contract(
			"MainThreadSampleShape/$sample",
			&json!({
				"Event": false,
				"EventForwarding": "None",
				"Guard": null,
				"Method": "$sample",
				"MountainForward": true,
				"MountainReply": "RelayResult",
				"ObjectKey": "sample",
				"Origin": "ExtHost",
				"Owner": "Split",
				"ProviderIDOwner": null,
				"RawRelay": true,
				"Refresh": null,
				"Register": false,
				"RequiresReplyRouting": true,
				"ReturnType": "Promise<number>",
				"ReturnVoid": false,
				"SideEffect": "NonOverlapping",
				"StockReply": "None",
			}),
			&mut Errors,
		);

		assert!(
			Errors.is_empty(),
			"explicit non-overlapping Split must be accepted: {Errors:?}"
		);
	}

	#[test]
	fn Contract_Rejects_Missing_Explicit_Contract_Fields() {
		let mut Errors = Vec::new();

		Validate_Contract(
			"MainThreadSampleShape/$sample",
			&json!({
				"Event": false,
				"Method": "$sample",
				"Owner": "StockRenderer",
				"ReturnType": "void",
			}),
			&mut Errors,
		);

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
	}

	#[test]
	fn Pre_Render_Skip_Wraps_Only_The_TypeScript_Render() {
		let Own = include_str!("MainThreadProtocol.rs");

		assert!(Own.contains(concat!("struct ", "Derived {")));

		assert!(Own.contains(concat!("fn ", "Derived_Rows(")));

		assert!(
			Own.contains(concat!(
				"fn Render(Derived:&Derived) -> ",
				"String {"
			))
		);

		assert!(Own.contains(concat!(
			"Derived_Rows(LandRoot, &Facts, ",
			"&Policy::Authored, &Source_Digest)"
		)));

		assert!(Own.contains(concat!(
			"::Generator::Codegen::Engine::Emit::",
			"Skip::Fn("
		)));

		assert!(Own.contains(concat!(
			"\"Codegen::Generator::MainThreadProtocol::",
			"Render/2\""
		)));

		assert!(Own.contains(concat!(
			"Constants::Producer,",
			"\n\t\tConstants::Renderer,",
			"\n\t\t&Source_Digest,",
			"\n\t\tDryRun,",
			"\n\t\t|| Ok(Render(&Derived).into_bytes()),"
		)));

		assert!(Own.contains(concat!(
			"if !DryRun {",
			"\n\t\tPublish(&Store_Path, &Derived.Store_Rows)"
		)));

		let Derive = Own
			.find(concat!("fn ", "Derived_Rows("))
			.expect("derived rows step");

		let Skip =
			Own.find(concat!("Emit::", "Skip::Fn(")).expect("pre-render probe");

		let Render = Own
			.find(concat!("|| Ok(Render(", "&Derived).into_bytes())"))
			.expect("render closure");

		let Publish = Own
			.find(concat!("Publish(&Store_Path, ", "&Derived.Store_Rows)"))
			.expect("row publish");

		assert!(Derive < Skip, "rows derive before the pre-render probe");

		assert!(Skip < Render, "the pre-render probe wraps the text render");

		assert!(
			Render < Publish,
			"real runs publish derived rows after a hit or miss"
		);
	}

	#[test]
	fn Emitted_Module_Derives_Parameter_Shapes_And_Payloads_At_Load() {
		let Own = include_str!("MainThreadProtocol.rs");

		assert!(Own.contains(concat!(
			"const MainThreadLegacyPayloadAliases: Readonly<Record<string, string>> = {}",

			";"
		)));

		assert!(Own.contains(concat!(
			"Object.fromEntries(MainThreadPayload",
			"Entries)"
		)));

		assert!(Own.contains(concat!(
			"legacy payload alias {AliasOf} does not match the aliased ",
			"MainThreadMethodRow payload"
		)));

		assert!(!Own.contains(concat!("ParameterShapes", ".into_iter()")));

		assert!(!Own.contains(concat!("PayloadByMethod", ".into_iter()")));

		assert!(Own.contains(concat!(
			"const MainThreadMethodRowValues: readonly MainThreadMethodRowValues[] = ["
		)));

		assert!(Own.contains(concat!(
			"const DecodeMainThreadMethodRow = (Values: MainThreadMethodRowValues)"
		)));

		assert!(Own.contains(concat!(
			"const DecodeMainThreadRawMethodContract = (Values: MainThreadRawMethodContractValues)"
		)));
	}

	#[test]
	fn Emitted_Module_Pools_Repeated_Strings_Payloads_And_Guards() {
		let Own = include_str!("MainThreadProtocol.rs");

		assert!(Own.contains("type MainThreadPooledString = string | number;"));

		assert!(Own.contains(
			"const MainThreadProtocolStringPool: readonly string[] = ["
		));

		assert!(Own.contains("const MainThreadProtocolPayloadPool: readonly MainThreadPayloadMapping[] = ["));

		assert!(Own.contains(
			"const MainThreadProtocolGuardPool: readonly MainThreadGuard[] = ["
		));

		assert!(Own.contains("const DecodeMainThreadProtocolString = (Value: MainThreadPooledString): string =>"));

		assert!(Own.contains("const DecodeMainThreadPayload = (Value: number): MainThreadPayloadMapping =>"));

		assert!(Own.contains("const DecodeMainThreadGuard = (Value: number | null): MainThreadGuard | null =>"));

		assert!(Own.contains("\\tPayload: number,"));

		assert!(Own.contains("\\tGuard: number | null,"));

		assert!(Own.contains("\\tShape: MainThreadPooledString,"));

		assert!(
			Own.contains("Payload: DecodeMainThreadPayload(PayloadIndex),")
		);

		assert!(Own.contains("Guard: DecodeMainThreadGuard(Guard),"));
	}

	#[test]
	fn Emitted_Module_Carries_Shape_Rows_And_Protocol_Digest() {
		let Own = include_str!("MainThreadProtocol.rs");

		assert!(Own.contains("export interface MainThreadShapeRow {"));

		assert!(Own.contains(
			"export const MainThreadShapeRows: Readonly<Record<string, MainThreadShapeRow>> = {};"
		));

		assert!(
			Own.contains("export const MainThreadProtocolDigest: string = {};")
		);

		assert!(Own.contains("\"ShapeRowCount\": Shape_Rows.len(),"));
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::Serialize;
use serde_json::{Map, Value, json};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
