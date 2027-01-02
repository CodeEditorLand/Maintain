//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Rows: derive the pure MainThread protocol rows and render inputs
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Facts:&Store::Upstream::VSCodeProtocol::Fact,
//!   Authored:&Policy::MainThreadProtocolPolicy, Source_Digest:&str) ->
//!   Result<Struct, String>`: validate the facts and typed policy, collect the
//!   upstream methods, read the stock customers, derive the wire, ownership,
//!   payload, shape and provenance rows and the typed derived-store rows, and
//!   return the first validation error before rendering.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive`; the
//!   parent module owns the shared contract.

/// Derive the pure MainThread protocol rows and render inputs.
pub fn Fn(
	LandRoot: &Path,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Authored: &Policy::MainThreadProtocolPolicy,

	Source_Digest: &str,
) -> Result<Struct, String> {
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
		let Declaring = Declaring_By_Key
			.get(Key.as_str())
			.map(String::as_str)
			.unwrap_or(Shape);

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

				StockRoot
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
				StockRoot,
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

	drop(Raw_Method_Rows);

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
		"FactsPath": Facts_Path,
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

	Ok(Struct {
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

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::{
	Constants::{Facts::Const as Facts_Path, StockRoot::Const as StockRoot},
	Contract::{
		EventForwarding::Fn as Is_Valid_Event_Forwarding,
		Origin::Fn as Is_Valid_Origin,
		Owner::Fn as IsOwner,
		Payload::Fn as ValidatePayload,
		SideEffect::Fn as Is_Valid_Side_Effect,
		Validate::Fn as Validate_Contract,
	},
	Derive::{
		Collect::Fn as Collect_Upstream_Methods,
		Field::{Params::Fn as Params, Str::Fn as Str},
		Infer::StockCustomers::Fn as InferStockCustomers,
		Output::Struct,
		Row::Fn as Derived_Row,
		Shape::{
			BareMethod::Fn as Bare_Method,
			EventForwarding::Fn as Event_Forwarding_Of,
			EventLike::Fn as Is_Event_Like,
			Guard::Fn as Guard_Of,
			ObjectKey::Fn as Object_Key,
			SideEffect::Fn as Side_Effect_Of,
		},
	},
	Policy,
};
