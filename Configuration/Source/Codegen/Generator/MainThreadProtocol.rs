//! # Codegen::Generator::MainThreadProtocol: emit the Cocoon MainThread wire, ownership and parameter-shape table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the Rest protocol
//!   facts (`Element/Rest/Generated/Fact/vscode-protocol.json`) and the
//!   authored `Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.
//!   json`, derive one row for every upstream `MainThread*Shape` method (wire
//!   name, ownership, parameter shape, payload mapping), render the TypeScript
//!   module through `Codegen::Engine::Table::Validate`, and write
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` through
//!   `Codegen::Engine::Emit::Write` only when bytes differ and `DryRun` is
//!   false.
//! - `MUST` refuse an unreviewed MainThread shape, a stale wire override or
//!   legacy row, a payload mapping whose argument index is out of range without
//!   an explicit `AllowOutOfRangeArguments` drift flag, and an ambiguous
//!   bare-name payload mapping (mechanism: collected `Errors` return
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
//! - Not yet compiled or registered in a built Maintain binary in this lane;
//!   registration is in `Generator.rs`, `Engine/Verb.rs`, `Engine/Run.rs` and
//!   `Engine/All/Operations.rs`.

mod Constants {
	pub const Facts:&str = "Element/Rest/Generated/Fact/vscode-protocol.json";

	pub const Policy:&str =
		"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json";

	pub const Target:&str =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	pub const Producer:&str = "Maintain Codegen MainThreadProtocol";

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
	let FactsText = std::fs::read_to_string(LandRoot.join(Constants::Facts))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"main-thread protocol: facts not read: {Why}"
			))
		})?;

	let Facts:Value = serde_json::from_str(&FactsText).map_err(|Why| {
		Enum::Manifest(format!(
			"main-thread protocol: facts invalid JSON: {Why}"
		))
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

	let Rendered = Render(LandRoot, &Facts, &Policy).map_err(Enum::Manifest)?;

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

fn Params(Fact:&Value) -> Vec<Value> {
	Fact.get("params")
		.and_then(Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.map(|Param| {
					json!({
						"Name": Str(Param, "name"),
						"Type": Str(Param, "type"),
						"Optional": Param.get("optional").and_then(Value::as_bool).unwrap_or(false),
						"Rest": Param.get("rest").and_then(Value::as_bool).unwrap_or(false),
					})
				})
				.collect()
		})
		.unwrap_or_default()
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

			Some(json!({ "Kind": "Object", "Fields": Value::Object(Fields) }))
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

			Some(json!({ "Kind": "ChatBuffers", "ArgumentIndex": Index }))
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
	Facts:&Value,
	Policy:&Value,
) -> Result<String, String> {
	let mut Errors:Vec<String> = Vec::new();

	if Policy.get("Schema").and_then(Value::as_str)
		!= Some("Land.MainThreadProtocolPolicy/1")
	{
		return Err("policy: expected Schema Land.MainThreadProtocolPolicy/1"
			.to_string());
	}

	let Shapes = Facts
		.get("protocol")
		.and_then(|Protocol| Protocol.get("shapes"))
		.and_then(Value::as_object)
		.ok_or_else(|| {
			"protocol facts: missing `protocol.shapes`".to_string()
		})?;

	let mut Upstream:BTreeMap<String, (String, String, Value)> =
		BTreeMap::new();

	for (Shape, ShapeFact) in Shapes {
		if !Shape.starts_with("MainThread") {
			continue;
		}

		if let Some(Methods) =
			ShapeFact.get("methods").and_then(Value::as_object)
		{
			for (Method, MethodFact) in Methods {
				Upstream.insert(
					format!("{Shape}/{Method}"),
					(Shape.clone(), Method.clone(), MethodFact.clone()),
				);
			}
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

			None if AmbiguousNames.contains(Bare) => format!("{Shape}.{Bare}"),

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

	// --- ownership (inferred from stock MainThread customers) ------------
	if Policy.get("Ownership").is_some() {
		return Err(
			"policy: Ownership is inferred from stock MainThread customers; remove the authored Ownership section"
				.to_string(),
		);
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

	for (Key, (Shape, Method, Fact)) in &Upstream {
		let Customer = StockCustomers.get(Shape).and_then(|Customers| {
			Customers.iter().find(|Customer| Customer.Methods.contains(Method))
		});

		let ReturnType =
			Fact.get("return").and_then(Value::as_str).unwrap_or("unknown");

		let (Owner, Reason) = match Customer {
			None => {
				(
					"Mountain".to_string(),
					format!(
						"no stock MainThread customer under {} implements {Shape}",
						Constants::StockRoot
					),
				)
			},

			Some(Customer) if ReturnType == "void" => {
				(
					"StockRenderer".to_string(),
					format!(
						"stock customer {}#{} implements {Method} with synchronous void return",
						Customer.File, Customer.Class
					),
				)
			},

			Some(Customer) => {
				(
					"Split".to_string(),
					format!(
						"stock customer {}#{} exists, but {Method} returns {ReturnType}; renderer-reply-only wait is not implemented, so raw relay and Mountain forwarding stay split",
						Customer.File, Customer.Class
					),
				)
			},
		};

		if !IsOwner(&Owner) {
			Errors.push(format!(
				"ownership for {Key}: derived invalid owner {Owner} (stock-customer inference failed)"
			));

			continue;
		}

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

		Rows.insert(
			Key.clone(),
			json!({
				"Shape": Shape,
				"Method": Method,
				"Wire": MethodTable.get(Key).cloned().unwrap_or_default(),
				"Owner": Owner,
				"Reason": Reason,
				"Parameters": Parameters,
				"TypeNames": Fact.get("paramTypes").cloned().unwrap_or_else(|| json!([])),
				"ReturnType": Fact.get("return").and_then(Value::as_str).unwrap_or("unknown"),
				"ReturnVoid": Fact.get("returnVoid").and_then(Value::as_bool).unwrap_or(false),
				"Event": Fact.get("event").and_then(Value::as_bool).unwrap_or(false),
				"Register": Fact.get("register").and_then(Value::as_bool).unwrap_or(false),
				"Payload": Payload,
			}),
		);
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

	let Provenance = json!({
		"Schema": "Land.MainThreadProtocolTable/1",
		"FactsPath": Constants::Facts,
		"PolicyPath": Constants::Policy,
		"ShapeCount": Upstream.values().map(|(Shape, _, _)| Shape.clone()).collect::<BTreeSet<String>>().len(),
		"MethodCount": Upstream.len(),
		"LegacyWireRowCount": LegacyWireTable.len(),
		"PayloadRowCount": PayloadByMethod.len(),
		"DriftPayloadRowCount": PayloadPolicy.map(|Rows| Rows.values().filter(|Row| Row.get("AllowOutOfRangeArguments").and_then(Value::as_bool) == Some(true)).count()).unwrap_or(0),
	});

	let ProvenanceLine = format!(
		"export const MainThreadProtocolProvenance: MainThreadProtocolProvenance = {};",
		Json(&Provenance)
	);
	let RowsLine = format!(
		"export const MainThreadMethodRows: Readonly<Record<string, MainThreadMethodRow>> = {};",
		Json(&Value::Object(Rows.into_iter().collect()))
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

	let mut StockCount = 0usize;
	let mut MountainCount = 0usize;
	let mut SplitCount = 0usize;
	for Row in Rows.values() {
		match Row.get("Owner").and_then(Value::as_str) {
			Some("StockRenderer") => StockCount += 1,
			Some("Mountain") => MountainCount += 1,
			Some("Split") => SplitCount += 1,
			_ => {},
		}
	}
	let OwnershipCounts = format!(
		"// Ownership counts: StockRenderer={StockCount} Mountain={MountainCount} Split={SplitCount}"
	);

	let Header = [
		"// Run: Maintain Codegen MainThreadProtocol",
		"// Check: Maintain Codegen MainThreadProtocol --Check",
		"//",
		"// Source facts: Element/Rest/Generated/Fact/vscode-protocol.json (parsed extHost.protocol.ts)",
		"// Ownership inferred from stock MainThread customers under Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts",
		"// Authored policy: Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json (wire and payload mappings only; no ownership rows)",
		OwnershipCounts.as_str(),
		"//",
		"// Every upstream MainThread*Shape method has one row here: wire name, ownership",
		"// decision, parameter shape and declarative payload mapping. Do not add hand",
		"// rows to this file; edit the authored policy and regenerate.",
		"",
		"export type MainThreadOwner = \"StockRenderer\" | \"Mountain\" | \"Split\";",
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
		"}",
		"",
		"export interface MainThreadProtocolProvenance {",
		"\treadonly Schema: string;",
		"\treadonly FactsPath: string;",
		"\treadonly PolicyPath: string;",
		"\treadonly ShapeCount: number;",
		"\treadonly MethodCount: number;",
		"\treadonly LegacyWireRowCount: number;",
		"\treadonly PayloadRowCount: number;",
		"\treadonly DriftPayloadRowCount: number;",
		"}",
		"",
		ProvenanceLine.as_str(),
		"",
		RowsLine.as_str(),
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

	Ok(Header.join("\n"))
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
	Upstream:&BTreeMap<String, (String, String, Value)>,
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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::Runtime::Error::{Enum, Result::Type};
