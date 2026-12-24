//! # Derive::Implementation::Derive::Fn: Derive the implementation-state ledger from the committed tables and facts.
//!
//! ## Contract
//!
//! - `Fn`: Derive the implementation-state ledger from the committed tables and facts.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Derive`; the parent module owns the shared contract.

/// Derive the implementation-state ledger from the committed tables and facts.
///
/// # Errors
///
/// Returns `Err` when a source table or fact cannot be read or parsed, when a
/// table has an unexpected shape, or when a generated TypeScript array cannot
/// be decoded.
pub fn Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<Ledger, String> {
	let GeneratedText = Read(LandRoot, GeneratedSurfaces)?;

	let GeneratedRows = Table(&GeneratedText, GeneratedSurfaces, "SURFACES")?;

	let NativeRows = Table(&GeneratedText, GeneratedSurfaces, "NATIVE")?;

	let NativeSet:BTreeSet<String> = NativeRows
		.iter()
		.filter_map(|Each| Each.get("Surface").cloned())
		.collect();

	let OverrideText = Read(LandRoot, OverrideSurfaces)?;

	let OverrideRows = Table(&OverrideText, OverrideSurfaces, "SURFACES")?;

	let RpcText = Read(LandRoot, Rpc)?;

	let Handlers = Table(&RpcText, Rpc, "HANDLERS")?;

	let Methods = Table(&RpcText, Rpc, "METHODS")?;

	let Dispatch = Table(&RpcText, Rpc, "DISPATCH")?;

	let Gaps = Table(&RpcText, Rpc, "GAPS")?;

	let GapSet:BTreeSet<String> =
		Gaps.iter().filter_map(|Each| Each.get("Surface").cloned()).collect();

	let mut Effective:BTreeMap<String, (String, String, String)> =
		BTreeMap::new();

	for Each in &GeneratedRows {
		if let (Some(Surface), Some(Provider)) =
			(Each.get("Surface"), Each.get("Provider"))
		{
			Effective.insert(
				Surface.clone(),
				(
					Provider.clone(),
					String::from("Generated"),
					String::from(GeneratedSurfaces),
				),
			);
		}
	}

	for Each in &OverrideRows {
		if let (Some(Surface), Some(Provider)) =
			(Each.get("Surface"), Each.get("Provider"))
		{
			Effective.insert(
				Surface.clone(),
				(
					Provider.clone(),
					String::from("Authored"),
					String::from(OverrideSurfaces),
				),
			);
		}
	}

	let mut Rows:Vec<Row> = Vec::new();

	let mut ShadowedRelay = 0usize;

	for (Surface, (Provider, Stage, Path)) in &Effective {
		let mut State = Provider.clone();

		let mut Provider = Provider.clone();

		let mut Evidence:Vec<String> = vec![Path.clone()];

		if GapSet.contains(Surface) {
			State = String::from("Missing");

			Provider = String::from("None");

			Evidence.push(String::from("RPC gap: EmptyShapeMethods"));
		}

		if NativeSet.contains(Surface) {
			Evidence.push(format!("Generated::Surfaces::NATIVE {Surface}"));
		}

		if let Some(Tile_Path) = ManualTile(LandRoot, Surface) {
			Evidence.push(format!("ManualTile:{Tile_Path}"));

			if State.as_str() != "Native" {
				if State.as_str() == "Relay" && Stage.as_str() == "Authored" {
					Evidence.push(String::from(
						"Dispatch:manual tile wins; override Relay unreachable",
					));

					ShadowedRelay += 1;
				} else {
					Evidence.push(String::from("Dispatch:manual tile wins"));
				}

				State = String::from("Native");

				Provider = String::from("Native");
			}
		}

		Rows.push(Row {
			ID:Surface.clone(),

			Kind:String::from("Surface"),

			State,

			Stage:Stage.clone(),

			Provider,

			Owner:String::from("Mountain"),

			Path:Path.clone(),

			Evidence,

			InFlight:false,

			Task:String::new(),
		});
	}

	for Each in &Dispatch {
		let Surface = Each.get("Surface").cloned().unwrap_or_default();

		let Shape = Each.get("Shape").cloned().unwrap_or_default();

		let Method = Each.get("Method").cloned().unwrap_or_default();

		Rows.push(Row {
			ID:format!("RPC/{Surface}"),

			Kind:String::from("Method"),

			State:String::from("Implemented"),

			Stage:String::from("Generated"),

			Provider:String::from("Dispatch"),

			Owner:String::from("Mountain"),

			Path:String::from(Rpc),

			Evidence:vec![format!("Shape:{Shape}"), format!("Method:{Method}")],

			InFlight:false,

			Task:String::new(),
		});
	}

	let RegistryText = Read(LandRoot, HandlerRegistry)?;

	let HandlersRegistry:Registry = serde_json::from_str(&RegistryText)
		.map_err(|Why| format!("implementation: {HandlerRegistry}: {Why}"))?;

	let mut HandlerWires:BTreeSet<String> = BTreeSet::new();

	for Each in &HandlersRegistry.Handlers {
		HandlerWires.insert(Each.WireName.clone());

		let State = match LandRoot.join(&Each.File).is_file() {
			true => String::from("Implemented"),

			false => String::from("Missing"),
		};

		Rows.push(Row {
			ID:format!("Handler/{}", Each.WireName),

			Kind:String::from("Handler"),

			State,

			Stage:String::from("Generated"),

			Provider:String::from("IPC"),

			Owner:String::from("Mountain"),

			Path:Each.File.clone(),

			Evidence:vec![
				String::from(HandlerRegistry),
				format!("Module:{}", Each.Module),
				format!("Function:{}", Each.FunctionName),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	let ClaimRows = Claims(&Read(LandRoot, EffectClaims)?, EffectClaims)?;

	for (Domain, Pattern, Kind) in &ClaimRows {
		Rows.push(Row {
			ID:format!("Claim/{Domain}/{Pattern}/{Kind}"),

			Kind:String::from("Claim"),

			State:String::from("Derived"),

			Stage:String::from("Generated"),

			Provider:String::from("Claim"),

			Owner:String::from("Mountain"),

			Path:String::from(EffectClaims),

			Evidence:vec![
				format!("Domain:{Domain}"),
				format!("Pattern:{Pattern}"),
				format!("Kind:{Kind}"),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	let ReverseText = Read(LandRoot, ReverseRoutes)?;

	let ReverseRows:Vec<ReverseRow> =
		JsonArray(&ReverseText, "export const ReverseRoutes")?;

	let mut ReverseKeys:BTreeSet<String> = BTreeSet::new();

	for Each in &ReverseRows {
		ReverseKeys.insert(Each.Key.clone());

		Rows.push(Row {
			ID:format!("Reverse/{}/{}", Each.Key, Each.Kind),

			Kind:String::from("Route"),

			State:String::from("Relay"),

			Stage:String::from("Derived"),

			Provider:String::from("Reverse"),

			Owner:String::from("Cocoon"),

			Path:String::from(ReverseRoutes),

			Evidence:vec![
				format!("Shape:{}", Each.Shape),
				format!("Proxy:{}", Each.Proxy),
				format!("Handler:{}", Each.HandlerId),
				format!("Source:{}", Each.Source),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	let TrackText = Read(LandRoot, TrackModel)?;

	let TrackDomains = Quoted(&TrackText, "pub fn Order()", "}");

	for Domain in &TrackDomains {
		Rows.push(Row {
			ID:format!("Track/{Domain}"),

			Kind:String::from("TrackDomain"),

			State:String::from("Implemented"),

			Stage:String::from("Generated"),

			Provider:String::from("Track"),

			Owner:String::from("Mountain"),

			Path:String::from(TrackModel),

			Evidence:vec![format!("Domain:{Domain}")],

			InFlight:false,

			Task:String::new(),
		});
	}

	let RelayText = Read(LandRoot, Relay)?;

	let RelayStrings = Quoted(&RelayText, "const MethodTable", "};");

	let mut RelayPairs:usize = 0;

	for Pair in RelayStrings.chunks(2) {
		if Pair.len() != 2 {
			continue;
		}

		Rows.push(Row {
			ID:format!("Relay/{}", Pair[0]),

			Kind:String::from("RelayMethod"),

			State:String::from("Relay"),

			Stage:String::from("Authored"),

			Provider:String::from("Relay"),

			Owner:String::from("Cocoon"),

			Path:String::from(Relay),

			Evidence:vec![
				format!("Key:{}", Pair[0]),
				format!("Wire:{}", Pair[1]),
			],

			InFlight:false,

			Task:String::new(),
		});

		RelayPairs += 1;
	}

	let SkyWires = Wires(
		&Read(LandRoot, SkyEvent)?,
		SkyEvent,
		"DefineSkyEvents",
		Some("sky://"),
	)?;

	let SkyText = Read(LandRoot, SkyChannels)?;

	let SkyRows:Vec<SkyChannelRow> =
		JsonArray(&SkyText, "export const SkyChannels")?;

	let Listened:BTreeMap<String, bool> = SkyRows
		.iter()
		.map(|Each| (Each.Name.clone(), Each.ListenedFromSky))
		.collect();

	for Wire in &SkyWires {
		let FromSky = Listened.get(Wire).copied().unwrap_or(false);

		Rows.push(Row {
			ID:format!("SkyEvent/{Wire}"),

			Kind:String::from("Event"),

			State:String::from("Implemented"),

			Stage:String::from("Authored"),

			Provider:String::from("Sky"),

			Owner:String::from("Common"),

			Path:String::from(SkyEvent),

			Evidence:vec![
				format!("ListenedFromSky:{FromSky}"),
				String::from(SkyChannels),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	let ChannelWires =
		Wires(&Read(LandRoot, Channel)?, Channel, "DefineChannels", None)?;

	let DispatchText = Read(LandRoot, DispatchMatch)?;

	let DispatchPrefixes = Prefixes(&DispatchText);

	let DispatchLiterals = ArmLiterals(&DispatchText);

	let VocabularyText = Read(LandRoot, StoreVocabulary)?;

	let VocabularyRows = Vocabulary(&VocabularyText);

	let DispatchConstants:BTreeMap<String, String> =
		VocabularyRefs(&DispatchText)
			.into_iter()
			.filter_map(|Name| {
				VocabularyRows.get(&Name).map(|Value| (Name, Value.clone()))
			})
			.collect();

	let InvokeText = Read(LandRoot, InvokeCommand)?;

	let InvokeEntry = InvokeText.contains("pub async fn MountainIPCInvoke");

	let mut ChannelPrefix = 0usize;

	let mut ChannelExact = 0usize;

	let mut ChannelConstant = 0usize;

	let mut ChannelEntry = 0usize;

	let mut ChannelUnmatched = 0usize;

	for Wire in &ChannelWires {
		let Has = HandlerWires.contains(Wire);

		let Prefix = DispatchPrefixes
			.iter()
			.find(|Each| Wire.starts_with(Each.as_str()));

		let Literal = DispatchLiterals.contains(Wire);

		let Constant = DispatchConstants
			.iter()
			.find(|(_, Value)| Value.as_str() == Wire.as_str());

		let Entry = InvokeEntry && Wire.as_str() == "MountainIPCInvoke";

		let Covered =
			Prefix.is_some() || Literal || Constant.is_some() || Entry;

		let State = match Has {
			true => String::from("Implemented"),

			false if Covered => String::from("Authored"),

			false => String::from("Missing"),
		};

		let mut Evidence:Vec<String> = vec![format!("Wire:{Wire}")];

		if Has {
			Evidence.push(format!("HandlerRegistry:{Wire}"));
		} else if let Some(Prefix) = Prefix {
			ChannelPrefix += 1;

			Evidence.push(format!("DispatchMatch:prefix:{Prefix}"));
		} else if Literal {
			ChannelExact += 1;

			Evidence.push(String::from("DispatchMatch:exact"));
		} else if let Some((Name, _)) = Constant {
			ChannelConstant += 1;

			Evidence.push(format!("DispatchMatch:constant:{Name}"));
		} else if Entry {
			ChannelEntry += 1;

			Evidence.push(String::from("DispatchEntry:MountainIPCInvoke"));
		} else {
			ChannelUnmatched += 1;

			Evidence.push(String::from("DispatchMatch:unmatched"));
		}

		let Provider = match State.as_str() {
			"Missing" => String::from("None"),

			_ => String::from("IPC"),
		};

		Rows.push(Row {
			ID:format!("Channel/{Wire}"),

			Kind:String::from("Channel"),

			State,

			Stage:String::from("Authored"),

			Provider,

			Owner:String::from("Common"),

			Path:String::from(Channel),

			Evidence,

			InFlight:false,

			Task:String::new(),
		});
	}

	let SurfaceRows:Vec<RestSurfaceRow> = Json(LandRoot, RestSurfaces)?;

	for Each in &SurfaceRows {
		Rows.push(Row {
			ID:format!("RestSurface/{}", Each.ID),

			Kind:String::from("Fact"),

			State:String::from("Derived"),

			Stage:String::from("Derived"),

			Provider:String::from("Fact"),

			Owner:String::from("Rest"),

			Path:String::from(RestSurfaces),

			Evidence:vec![
				format!("Plane:{}", Each.Plane),
				format!("Mechanism:{}", Each.Mechanism),
				format!("Status:{}", Each.Status),
				format!("Derivation:{}", Each.Derivation),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	let ProxyRows:Vec<RestProxyRow> = Json(LandRoot, RestProxies)?;

	for Each in &ProxyRows {
		Rows.push(Row {
			ID:format!("RestProxy/{}", Each.ID),

			Kind:String::from("Proxy"),

			State:String::from("Derived"),

			Stage:String::from("Derived"),

			Provider:String::from("Proxy"),

			Owner:String::from("Rest"),

			Path:String::from(RestProxies),

			Evidence:vec![
				format!("Interface:{}", Each.Interface),
				format!("Module:{}", Each.Module),
				format!("Side:{}", Each.Side),
				format!("Derivation:{}", Each.Derivation),
			],

			InFlight:false,

			Task:String::new(),
		});
	}

	Mark(&mut Rows, InFlight);

	let ServiceCount = Json::<serde_json::Value>(LandRoot, RestServices)?.len();

	let RestChannelCount =
		Json::<serde_json::Value>(LandRoot, RestChannels)?.len();

	let EventCount = Json::<serde_json::Value>(LandRoot, RestEvents)?.len();

	let VSCodeApiFiles = SurfaceFiles(
		LandRoot,
		"Element/Mountain/Configuration/Source/VSCodeAPI",
		"VSCodeAPI",
	)?;

	let ExtHostFiles = SurfaceFiles(
		LandRoot,
		"Element/Mountain/Configuration/Source/ExtHostRPC",
		"ExtHostRPC",
	)?;

	let VSCodeFiles = SurfaceFiles(
		LandRoot,
		"Element/Mountain/Configuration/Source/VSCode",
		"VSCode",
	)?;

	let GenVSCode:BTreeSet<String> = GeneratedRows
		.iter()
		.filter_map(|Each| Each.get("Surface"))
		.filter(|Each| Each.starts_with("VSCodeAPI/"))
		.cloned()
		.collect();

	let GenExtHost:BTreeSet<String> = GeneratedRows
		.iter()
		.filter_map(|Each| Each.get("Surface"))
		.filter(|Each| Each.starts_with("ExtHostRPC/"))
		.cloned()
		.collect();

	let ModuleTrees:Vec<ModuleTree> = vec![
		ModuleTree {
			Module:String::from("VSCodeAPI"),

			Directory:String::from(
				"Element/Mountain/Configuration/Source/VSCodeAPI",
			),

			Family:String::from("VSCodeAPI"),

			Implemented:VSCodeApiFiles.len(),

			Missing:GenVSCode.len().saturating_sub(VSCodeApiFiles.len()),

			WaterRows:GenVSCode.len(),

			Note:format!(
				"Unique Surface rows (SURFACES; the NATIVE handler table repeats \
				 rows and is deduplicated): {} Water rows, {} implemented, {} \
				 missing.",
				GenVSCode.len(),
				VSCodeApiFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeApiFiles.len()),
			),
		},
		ModuleTree {
			Module:String::from("ExtHostRPC"),

			Directory:String::from(
				"Element/Mountain/Configuration/Source/ExtHostRPC",
			),

			Family:String::from("ExtHostRPC"),

			Implemented:ExtHostFiles.len(),

			Missing:GenExtHost.len().saturating_sub(ExtHostFiles.len()),

			WaterRows:GenExtHost.len(),

			Note:format!(
				"{} unique shape rows, {} method tile file.",
				GenExtHost.len(),
				ExtHostFiles.len(),
			),
		},
		ModuleTree {
			Module:String::from("VSCode"),

			Directory:String::from(
				"Element/Mountain/Configuration/Source/VSCode",
			),

			Family:String::from("VSCode"),

			Implemented:VSCodeFiles.len(),

			Missing:0,

			WaterRows:0,

			Note:String::from(
				"No Water table carries VSCode/* rows; Source file set is the \
				 data.",
			),
		},
	];

	let MainContextText = Read(LandRoot, MainContext)?;

	let MainShapes = MainContextText
		.lines()
		.filter(|Line| Line.starts_with("\t{ Corroborated:"))
		.count();

	let MainMethods = MainContextText
		.lines()
		.filter(|Line| Line.starts_with("\t{ Evidence:"))
		.count();

	let PolicyText = Read(LandRoot, ReversePolicy)?;

	let TileText = Read(LandRoot, Tile)?;

	let RouteText = Read(LandRoot, Route)?;

	let RouteRows = Table(&RouteText, Route, "ROUTES")?.len();

	let RoutePresets = DeclaredLen(&RouteText, "PRESETS");

	let SummaryText = Read(LandRoot, WaterSummary)?;

	let Summary:serde_json::Value = serde_json::from_str(&SummaryText)
		.map_err(|Why| format!("implementation: {WaterSummary}: {Why}"))?;

	let SummaryCount = |Key:&str| -> usize {
		Summary
			.get("route")
			.and_then(|Each| Each.get("counts"))
			.and_then(|Each| Each.get(Key))
			.and_then(|Each| Each.as_u64())
			.map(|Each| Each as usize)
			.unwrap_or(0)
	};

	let ReverseArtifacts = Summary
		.get("reverse")
		.and_then(|Each| Each.get("artifacts"))
		.and_then(|Each| Each.as_array())
		.map(|Each| Each.len())
		.unwrap_or(0);

	let Generation = JsonValue(LandRoot, GenerationRegistry)?;

	let GenerationGenerators =
		Generation.get("Generators").and_then(|Each| Each.as_array());

	let GenerationCount = |Status:&str| -> usize {
		GenerationGenerators
			.map(|Each| {
				Each.iter()
					.filter(|Row| {
						Row.get("Status").and_then(|Each| Each.as_str())
							== Some(Status)
					})
					.count()
			})
			.unwrap_or(0)
	};

	let GenerationTsrs = GenerationGenerators
		.map(|Each| {
			Each.iter()
				.filter(|Row| {
					Row.get("Renderer").and_then(|Each| Each.as_str())
						== Some("tsrs")
				})
				.count()
		})
		.unwrap_or(0);

	let GenerationRows =
		GenerationGenerators.map(|Each| Each.len()).unwrap_or(0);

	let GenerationOutputs:usize = GenerationGenerators
		.map(|Each| {
			Each.iter()
				.map(|Row| {
					Row.get("Outputs")
						.and_then(|Each| Each.as_array())
						.map(|Each| Each.len())
						.unwrap_or(0)
				})
				.sum()
		})
		.unwrap_or(0);

	let GenerationOwners = Generation
		.get("Owners")
		.and_then(|Each| Each.as_array())
		.map(|Each| Each.len())
		.unwrap_or(0);

	let Exchange = JsonValue(LandRoot, ExchangeGeneration)?;

	let ExchangeCount = |Key:&str| -> usize {
		Exchange
			.get("counts")
			.and_then(|Each| Each.get(Key))
			.and_then(|Each| Each.as_u64())
			.map(|Each| Each as usize)
			.unwrap_or(0)
	};

	let CommonDTOValue = JsonValue(LandRoot, CommonDTO)?;

	let DTOFamilies =
		CommonDTOValue.get("Families").and_then(|Each| Each.as_array());

	let DTOFamilyCount = DTOFamilies.map(|Each| Each.len()).unwrap_or(0);

	let DTONames:usize = DTOFamilies
		.map(|Each| {
			Each.iter()
				.map(|Family| {
					Family
						.get("Structs")
						.and_then(|Each| Each.as_array())
						.map(|Each| Each.len())
						.unwrap_or(0)
				})
				.sum()
		})
		.unwrap_or(0);

	let DTOOutputs:usize = DTOFamilies
		.map(|Each| {
			Each.iter()
				.map(|Family| {
					Family
						.get("Outputs")
						.and_then(|Each| Each.as_object())
						.map(|Each| Each.len())
						.unwrap_or(0)
				})
				.sum()
		})
		.unwrap_or(0);

	let MountainDTOValue = JsonValue(LandRoot, MountainDTO)?;

	let DTOMapped = MountainDTOValue
		.get("Mapped")
		.and_then(|Each| Each.as_array())
		.map(|Each| Each.len())
		.unwrap_or(0);

	let DTOPending = MountainDTOValue
		.get("Pending")
		.and_then(|Each| Each.as_array())
		.map(|Each| Each.len())
		.unwrap_or(0);

	let DTOAllow = MountainDTOValue
		.get("Allow")
		.and_then(|Each| Each.as_array())
		.map(|Each| Each.len())
		.unwrap_or(0);

	let DTOSites = DTOMapped + DTOPending + DTOAllow;

	let TransportText = Read(LandRoot, TransportManifest)?;

	let TransportEntries = UsizeConst(&TransportText, "ENTRY_COUNT");

	let TransportChannels = UsizeConst(&TransportText, "CHANNEL_COUNT");

	let TransportClassified = UsizeConst(&TransportText, "CLASSIFIED_COUNT");

	let VineRouteText = Read(LandRoot, VineRoute)?;

	let VineRoutes = Section(&VineRouteText, "pub const ROUTES")
		.map(|Each| CountLines(Each, "\t(\""))
		.unwrap_or(0);

	let CocoonRouteText = Read(LandRoot, CocoonRoute)?;

	let CocoonPolicies =
		Section(&CocoonRouteText, "const RoutePolicies")
			.map(|Each| CountLines(Each, "\t[\""))
			.unwrap_or(0);

	let WindRouteText = Read(LandRoot, WindRoute)?;

	let WindPresets = Section(&WindRouteText, "export const RoutePresets")
		.map(|Each| {
			Each.lines()
				.filter(|Line| {
					Line.starts_with('\t')
						&& !Line.starts_with("\t\t")
						&& Line.trim_end().ends_with('{')
				})
				.count()
		})
		.unwrap_or(0);

	let RouteRecordText = Read(LandRoot, RouteRecord)?;

	let RouteTransports = DeclaredLen(&RouteRecordText, "TRANSPORTS");

	let PolicyKeys = Section(&PolicyText, "export const RouteKeyGroups")
		.map(|Each| {
			Each.lines().filter(|Line| Line.starts_with("\t\t\t\"")).count()
		})
		.unwrap_or(0);

	let PolicyBindings = Section(&PolicyText, "export const RouteBindings")
		.map(|Each| Each.matches("\"Key\":").count())
		.unwrap_or(0);

	let PolicyKinds = Section(&PolicyText, "export const RouteKindOverrides")
		.map(|Each| Each.matches("\"Key\":").count())
		.unwrap_or(0);

	let PolicyAliases = Section(&PolicyText, "export const LegacyAliasGroups")
		.map(|Each| {
			Each.lines().filter(|Line| Line.starts_with("\t\t\t\"")).count()
		})
		.unwrap_or(0);

	let PolicyUnmapped =
		Section(&PolicyText, "export const UnmappedProtocolMethods")
			.map(|Each| {
				Each.lines().filter(|Line| Line.starts_with("\t\"")).count()
			})
			.unwrap_or(0);

	let PolicyAliasShapes =
		Section(&PolicyText, "export const ProtocolShapeAliases")
			.map(|Each| {
				Each.lines().filter(|Line| Line.starts_with("\t\"")).count()
			})
			.unwrap_or(0);

	let RelayRows = Section(&RelayText, "const MethodTable")
		.map(|Each| Each.matches("Shape/$").count())
		.unwrap_or(0);

	let Tiles = TileText.matches("::SURFACE,").count();

	let ReverseNotification =
		ReverseRows.iter().filter(|Each| Each.Kind == "Notification").count();

	let ReverseRequest =
		ReverseRows.iter().filter(|Each| Each.Kind == "Request").count();

	let ChannelWithHandler =
		ChannelWires.iter().filter(|Wire| HandlerWires.contains(*Wire)).count();

	let mut NativeCount = 0usize;

	let mut RelayCount = 0usize;

	let mut DiscardCount = 0usize;

	let mut PassthroughCount = 0usize;

	for (_, (Provider, ..)) in &Effective {
		match Provider.as_str() {
			"Native" => NativeCount += 1,

			"Relay" => RelayCount += 1,

			"Discard" => DiscardCount += 1,

			"Passthrough" => PassthroughCount += 1,

			_ => {},
		}
	}

	let mut ByState:BTreeMap<String, usize> = BTreeMap::new();

	let mut ByStage:BTreeMap<String, usize> = BTreeMap::new();

	let mut ByKind:BTreeMap<String, usize> = BTreeMap::new();

	let mut ByProvider:BTreeMap<String, usize> = BTreeMap::new();

	for Each in &Rows {
		*ByState.entry(Each.State.clone()).or_insert(0) += 1;

		*ByStage.entry(Each.Stage.clone()).or_insert(0) += 1;

		*ByKind.entry(Each.Kind.clone()).or_insert(0) += 1;

		*ByProvider.entry(Each.Provider.clone()).or_insert(0) += 1;
	}

	let InFlightCount = Rows.iter().filter(|Each| Each.InFlight).count();

	let InFlightSky = Rows
		.iter()
		.filter(|Each| Each.InFlight && Each.Kind == "Event")
		.count();

	let InFlightChannel = Rows
		.iter()
		.filter(|Each| Each.InFlight && Each.Kind == "Channel")
		.count();

	let InFlightRelay = Rows
		.iter()
		.filter(|Each| Each.InFlight && Each.Kind == "RelayMethod")
		.count();

	let InFlightRoute = Rows
		.iter()
		.filter(|Each| Each.InFlight && Each.Kind == "Route")
		.count();

	let OverrideNative = OverrideRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Native")
				.unwrap_or(false)
		})
		.count();

	let OverrideRelay = OverrideRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Relay")
				.unwrap_or(false)
		})
		.count();

	let OverrideDiscard = OverrideRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Discard")
				.unwrap_or(false)
		})
		.count();

	let OverridePassthrough = OverrideRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Passthrough")
				.unwrap_or(false)
		})
		.count();

	let GeneratedNative = GeneratedRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Native")
				.unwrap_or(false)
		})
		.count();

	let GeneratedPassthrough = GeneratedRows
		.iter()
		.filter(|Each| {
			Each.get("Provider")
				.map(|Value| Value.as_str() == "Passthrough")
				.unwrap_or(false)
		})
		.count();

	let mut Pins:BTreeMap<String, usize> = BTreeMap::new();

	Pins.insert(String::from("Water.Surfaces.Generated"), GeneratedRows.len());

	Pins.insert(String::from("Water.Surfaces.Override"), OverrideRows.len());

	Pins.insert(String::from("Water.Surfaces.Native"), NativeCount);

	Pins.insert(String::from("Water.Surfaces.Relay"), RelayCount);

	Pins.insert(String::from("Water.Surfaces.Discard"), DiscardCount);

	Pins.insert(String::from("Water.Surfaces.Passthrough"), PassthroughCount);

	Pins.insert(String::from("Water.Rpc.Handlers"), Handlers.len());

	Pins.insert(String::from("Water.Rpc.Methods"), Methods.len());

	Pins.insert(String::from("Water.Rpc.Dispatch"), Dispatch.len());

	Pins.insert(String::from("Water.Rpc.Gaps"), Gaps.len());

	Pins.insert(String::from("Water.Route.Rows"), RouteRows);

	Pins.insert(String::from("Water.MainContext.Shapes"), MainShapes);

	Pins.insert(String::from("Water.MainContext.Methods"), MainMethods);

	Pins.insert(
		String::from("HandlerRegistry.Handlers"),
		HandlersRegistry.Handlers.len(),
	);

	Pins.insert(String::from("EffectClaims.Rows"), ClaimRows.len());

	Pins.insert(String::from("Reverse.Rows"), ReverseRows.len());

	Pins.insert(String::from("Reverse.Notification"), ReverseNotification);

	Pins.insert(String::from("Reverse.Request"), ReverseRequest);

	Pins.insert(String::from("Reverse.DistinctKeys"), ReverseKeys.len());

	Pins.insert(String::from("SkyEvent.Wires"), SkyWires.len());

	Pins.insert(String::from("SkyChannels.Rows"), SkyRows.len());

	Pins.insert(String::from("Channel.Wires"), ChannelWires.len());

	Pins.insert(String::from("Channel.WithHandler"), ChannelWithHandler);

	Pins.insert(String::from("Rest.Surfaces"), SurfaceRows.len());

	Pins.insert(String::from("Rest.Proxies"), ProxyRows.len());

	Pins.insert(String::from("Rest.Services"), ServiceCount);

	Pins.insert(String::from("Rest.Channels"), RestChannelCount);

	Pins.insert(String::from("Rest.Events"), EventCount);

	Pins.insert(
		String::from("ModuleTree.VSCodeAPI.Implemented"),
		VSCodeApiFiles.len(),
	);

	Pins.insert(
		String::from("ModuleTree.VSCodeAPI.Missing"),
		GenVSCode.len().saturating_sub(VSCodeApiFiles.len()),
	);

	Pins.insert(
		String::from("ModuleTree.ExtHostRPC.Implemented"),
		ExtHostFiles.len(),
	);

	Pins.insert(
		String::from("ModuleTree.ExtHostRPC.Missing"),
		GenExtHost.len().saturating_sub(ExtHostFiles.len()),
	);

	Pins.insert(
		String::from("ModuleTree.VSCode.Implemented"),
		VSCodeFiles.len(),
	);

	Pins.insert(String::from("ModuleTree.VSCode.Missing"), 0);

	Pins.insert(String::from("Tile.TILES"), Tiles);

	Pins.insert(String::from("Relay.MethodTable"), RelayPairs);

	Pins.insert(String::from("Track.Domains"), TrackDomains.len());

	Pins.insert(String::from("ReversePolicy.RouteKeyGroups"), PolicyKeys);

	Pins.insert(String::from("ReversePolicy.RouteBindings"), PolicyBindings);

	Pins.insert(String::from("ReversePolicy.RouteKindOverrides"), PolicyKinds);

	Pins.insert(String::from("ReversePolicy.LegacyAlias"), PolicyAliases);

	Pins.insert(
		String::from("ReversePolicy.UnmappedProtocolMethods"),
		PolicyUnmapped,
	);

	Pins.insert(
		String::from("ReversePolicy.ProtocolShapeAliases"),
		PolicyAliasShapes,
	);

	Pins.insert(
		String::from("Water.Surfaces.ShadowedOverrideRelay"),
		ShadowedRelay,
	);

	Pins.insert(String::from("Water.Surfaces.Override.Native"), OverrideNative);

	Pins.insert(String::from("Water.Surfaces.Override.Relay"), OverrideRelay);

	Pins.insert(
		String::from("Water.Surfaces.Override.Discard"),
		OverrideDiscard,
	);

	Pins.insert(
		String::from("Water.Surfaces.Override.Passthrough"),
		OverridePassthrough,
	);

	Pins.insert(
		String::from("Water.Surfaces.Generated.Native"),
		GeneratedNative,
	);

	Pins.insert(
		String::from("Water.Surfaces.Generated.Passthrough"),
		GeneratedPassthrough,
	);

	Pins.insert(String::from("Water.Route.Total"), SummaryCount("total"));

	Pins.insert(String::from("Water.Route.Invalid"), SummaryCount("invalid"));

	Pins.insert(
		String::from("Water.Route.Combinations"),
		SummaryCount("combinations"),
	);

	Pins.insert(
		String::from("Water.Route.CombinationsValid"),
		SummaryCount("combinationsValid"),
	);

	Pins.insert(
		String::from("Water.Route.CombinationsInvalid"),
		SummaryCount("combinationsInvalid"),
	);

	Pins.insert(String::from("Water.Route.Profiles"), SummaryCount("profiles"));

	Pins.insert(String::from("Water.Route.Overlays"), SummaryCount("overlays"));

	Pins.insert(String::from("Water.Route.Routes"), SummaryCount("routes"));

	Pins.insert(String::from("Water.Route.Gate"), SummaryCount("gate"));

	Pins.insert(String::from("Water.Route.ReverseArtifacts"), ReverseArtifacts);

	Pins.insert(String::from("Channel.DispatchPrefix"), ChannelPrefix);

	Pins.insert(String::from("Channel.DispatchExact"), ChannelExact);

	Pins.insert(String::from("Channel.DispatchConstant"), ChannelConstant);

	Pins.insert(String::from("Channel.DispatchEntry"), ChannelEntry);

	Pins.insert(String::from("Channel.Unmatched"), ChannelUnmatched);

	Pins.insert(
		String::from("Channel.Authored"),
		ChannelPrefix + ChannelExact + ChannelConstant + ChannelEntry,
	);

	Pins.insert(String::from("DispatchMatch.Prefixes"), DispatchPrefixes.len());

	Pins.insert(
		String::from("DispatchMatch.ExactLiterals"),
		DispatchLiterals.len(),
	);

	Pins.insert(
		String::from("DispatchMatch.VocabularyConstants"),
		DispatchConstants.len(),
	);

	Pins.insert(
		String::from("DispatchMatch.VocabularyRefs"),
		VocabularyRefs(&DispatchText).len(),
	);

	Pins.insert(
		String::from("Store.Vocabulary.Constants"),
		VocabularyRows.len(),
	);

	Pins.insert(String::from("Tile.VSCodeAPI.Files"), VSCodeApiFiles.len());

	Pins.insert(String::from("Tile.ExtHostRPC.Files"), ExtHostFiles.len());

	Pins.insert(String::from("Generation.Rows"), GenerationRows);

	Pins.insert(String::from("Generation.Outputs"), GenerationOutputs);

	Pins.insert(String::from("Generation.Owners"), GenerationOwners);

	Pins.insert(
		String::from("Generation.Registered"),
		GenerationCount("Registered"),
	);

	Pins.insert(
		String::from("Generation.Migrated"),
		GenerationCount("Migrated"),
	);

	Pins.insert(String::from("Generation.Legacy"), GenerationCount("Legacy"));

	Pins.insert(String::from("Generation.Renderer.Tsrs"), GenerationTsrs);

	Pins.insert(
		String::from("Exchange.Generation.Generators"),
		ExchangeCount("generators"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Outputs"),
		ExchangeCount("outputs"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Owners"),
		ExchangeCount("owners"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Registered"),
		ExchangeCount("registered"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Migrated"),
		ExchangeCount("migrated"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Legacy"),
		ExchangeCount("legacy"),
	);

	Pins.insert(
		String::from("Exchange.Generation.Dialects"),
		ExchangeCount("dialects"),
	);

	Pins.insert(String::from("DTO.Families"), DTOFamilyCount);

	Pins.insert(String::from("DTO.Names"), DTONames);

	Pins.insert(String::from("DTO.Outputs"), DTOOutputs);

	Pins.insert(String::from("DTO.Mapped"), DTOMapped);

	Pins.insert(String::from("DTO.Pending"), DTOPending);

	Pins.insert(String::from("DTO.Allow"), DTOAllow);

	Pins.insert(String::from("DTO.Sites"), DTOSites);

	Pins.insert(String::from("Transport.Manifest.Entries"), TransportEntries);

	Pins.insert(String::from("Transport.Manifest.Channels"), TransportChannels);

	Pins.insert(
		String::from("Transport.Manifest.Classified"),
		TransportClassified,
	);

	Pins.insert(String::from("Water.Route.Presets"), RoutePresets);

	Pins.insert(String::from("Water.Route.VineCocoon"), VineRoutes);

	Pins.insert(String::from("Water.Route.Cocoon"), CocoonPolicies);

	Pins.insert(String::from("Water.Route.Wind"), WindPresets);

	Pins.insert(String::from("Water.Route.Transports"), RouteTransports);

	let Sources:Vec<Source> = vec![
		Source {
			ID:String::from("Rest.Surfaces"),

			Kind:String::from("RestFact"),

			Path:String::from(RestSurfaces),

			Rows:SurfaceRows.len(),

			Role:String::from("Derived surface rows; recursed into Fact rows."),
		},
		Source {
			ID:String::from("Rest.Proxies"),

			Kind:String::from("RestFact"),

			Path:String::from(RestProxies),

			Rows:ProxyRows.len(),

			Role:String::from(
				"Derived proxy identifiers; recursed into Proxy rows.",
			),
		},
		Source {
			ID:String::from("Rest.Services"),

			Kind:String::from("RestFact"),

			Path:String::from(RestServices),

			Rows:ServiceCount,

			Role:String::from("Service fact count; not row-enumerated."),
		},
		Source {
			ID:String::from("Rest.Channels"),

			Kind:String::from("RestFact"),

			Path:String::from(RestChannels),

			Rows:RestChannelCount,

			Role:String::from("Channel fact count; not row-enumerated."),
		},
		Source {
			ID:String::from("Rest.Events"),

			Kind:String::from("RestFact"),

			Path:String::from(RestEvents),

			Rows:EventCount,

			Role:String::from("Event fact count; not row-enumerated."),
		},
		Source {
			ID:String::from("Rest.Schemas"),

			Kind:String::from("RestFact"),

			Path:String::from(RestSchemas),

			Rows:0,

			Role:String::from(
				"105MB schema fact; consumed by Reverse/Water, not row-enumerated \
				 by this ledger.",
			),
		},
		Source {
			ID:String::from("Water.Surfaces.Generated"),

			Kind:String::from("WaterGenerated"),

			Path:String::from(GeneratedSurfaces),

			Rows:GeneratedRows.len(),

			Role:format!(
				"Generated product surface rows plus NATIVE handler rows ({}).",
				NativeSet.len(),
			),
		},
		Source {
			ID:String::from("Water.Surfaces.Override"),

			Kind:String::from("WaterOverride"),

			Path:String::from(OverrideSurfaces),

			Rows:OverrideRows.len(),

			Role:String::from(
				"Authored override rows merged over generated surfaces.",
			),
		},
		Source {
			ID:String::from("Water.RPC"),

			Kind:String::from("WaterGenerated"),

			Path:String::from(Rpc),

			Rows:Handlers.len(),

			Role:format!(
				"{} handlers, {} methods, {} dispatch rows, {} gaps.",
				Handlers.len(),
				Methods.len(),
				Dispatch.len(),
				Gaps.len(),
			),
		},
		Source {
			ID:String::from("Water.Route"),

			Kind:String::from("WaterGenerated"),

			Path:String::from(Route),

			Rows:RouteRows,

			Role:format!(
				"{} valid route rows ({} total, {} invalid).",
				RouteRows,
				SummaryCount("total"),
				SummaryCount("invalid"),
			),
		},
		Source {
			ID:String::from("Water.MainContext"),

			Kind:String::from("WaterGenerated"),

			Path:String::from(MainContext),

			Rows:MainShapes,

			Role:format!(
				"{} shapes, {} relay methods, 0 upstream.",
				MainShapes, MainMethods,
			),
		},
		Source {
			ID:String::from("Mountain.HandlerRegistry"),

			Kind:String::from("GeneratedRegistry"),

			Path:String::from(HandlerRegistry),

			Rows:HandlersRegistry.Handlers.len(),

			Role:String::from(
				"Generated Wind IPC handler registry; each handler file checked.",
			),
		},
		Source {
			ID:String::from("Mountain.EffectClaims"),

			Kind:String::from("GeneratedTable"),

			Path:String::from(EffectClaims),

			Rows:ClaimRows.len(),

			Role:String::from(
				"Generated effect claim rows (Rest effectClaims fact).",
			),
		},
		Source {
			ID:String::from("Cocoon.ReverseRoutes"),

			Kind:String::from("GeneratedTable"),

			Path:String::from(ReverseRoutes),

			Rows:ReverseRows.len(),

			Role:String::from("Generated reverse route rows."),
		},
		Source {
			ID:String::from("Common.SkyEvent"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(SkyEvent),

			Rows:SkyWires.len(),

			Role:String::from(
				"Authored sky wire registry; joined to generated SkyChannels.",
			),
		},
		Source {
			ID:String::from("Sky.SkyChannels"),

			Kind:String::from("GeneratedTable"),

			Path:String::from(SkyChannels),

			Rows:SkyRows.len(),

			Role:String::from("Generated emitter/listener mirror."),
		},
		Source {
			ID:String::from("Common.Channel"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(Channel),

			Rows:ChannelWires.len(),

			Role:String::from("Authored Wind/Mountain wire registry."),
		},
		Source {
			ID:String::from("Mountain.TrackModel"),

			Kind:String::from("GeneratedTable"),

			Path:String::from(TrackModel),

			Rows:TrackDomains.len(),

			Role:String::from("Generated Track domain order."),
		},
		Source {
			ID:String::from("Cocoon.Relay"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(Relay),

			Rows:RelayPairs,

			Role:String::from("Authored Relay MethodTable entries."),
		},
		Source {
			ID:String::from("Wind.SkyEvent"),

			Kind:String::from("GeneratedMirror"),

			Path:String::from(WindSkyEvent),

			Rows:SkyWires.len(),

			Role:String::from(
				"Generated mirror of Common.SkyEvent; not duplicated as rows.",
			),
		},
		Source {
			ID:String::from("Wind.Channel"),

			Kind:String::from("GeneratedMirror"),

			Path:String::from(WindChannel),

			Rows:ChannelWires.len(),

			Role:String::from(
				"Generated mirror of Common.Channel; not duplicated as rows.",
			),
		},
		Source {
			ID:String::from("Mountain.DispatchMatch"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(DispatchMatch),

			Rows:DispatchPrefixes.len() + DispatchLiterals.len(),

			Role:String::from(
				"Authored Wind IPC dispatch arms; prefix guards and exact \
				 literals parsed for Channel coverage.",
			),
		},
		Source {
			ID:String::from("Store.Vocabulary"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(StoreVocabulary),

			Rows:VocabularyRows.len(),

			Role:String::from(
				"Store IPC wire constants resolved from DispatchMatch arms.",
			),
		},
		Source {
			ID:String::from("Water.Emit.Summary"),

			Kind:String::from("GeneratedSummary"),

			Path:String::from(WaterSummary),

			Rows:0,

			Role:String::from(
				"Route selection counts (10 fields) and 7 reverse artifacts; \
				 pinned, not row-enumerated.",
			),
		},
		Source {
			ID:String::from("Mountain.Tile"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(Tile),

			Rows:Tiles,

			Role:String::from("Manual tile registry; TILES rows counted."),
		},
		Source {
			ID:String::from("Cocoon.ReversePolicy"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(ReversePolicy),

			Rows:PolicyKeys + PolicyBindings + PolicyKinds + PolicyAliases,

			Role:String::from(
				"Authored reverse policy rows; audit-only exports \
				 UnmappedProtocolMethods and ProtocolShapeAliases.",
			),
		},
		Source {
			ID:String::from("Maintain.Generation"),

			Kind:String::from("AuthoredRegistry"),

			Path:String::from(GenerationRegistry),

			Rows:GenerationRows,

			Role:format!(
				"Authored generation registry; {} generators, {} outputs, {} \
				 owners, {} tsrs renderers, {} Registered / {} Migrated / {} \
				 Legacy.",
				GenerationRows,
				GenerationOutputs,
				GenerationOwners,
				GenerationTsrs,
				GenerationCount("Registered"),
				GenerationCount("Migrated"),
				GenerationCount("Legacy"),
			),
		},
		Source {
			ID:String::from("Exchange.Generation"),

			Kind:String::from("GeneratedCatalog"),

			Path:String::from(ExchangeGeneration),

			Rows:ExchangeCount("generators"),

			Role:format!(
				"Derived Exchange generation catalog; {} generators, {} \
				 outputs, {} owners, {} Registered / {} Migrated / {} Legacy.",
				ExchangeCount("generators"),
				ExchangeCount("outputs"),
				ExchangeCount("owners"),
				ExchangeCount("registered"),
				ExchangeCount("migrated"),
				ExchangeCount("legacy"),
			),
		},
		Source {
			ID:String::from("Common.DTO"),

			Kind:String::from("AuthoredManifest"),

			Path:String::from(CommonDTO),

			Rows:DTOFamilyCount,

			Role:format!(
				"Authored Common DTO manifest; {} families, {} names, {} \
				 outputs.",
				DTOFamilyCount, DTONames, DTOOutputs,
			),
		},
		Source {
			ID:String::from("Mountain.DTO"),

			Kind:String::from("AuthoredManifest"),

			Path:String::from(MountainDTO),

			Rows:DTOSites,

			Role:format!(
				"Authored Mountain DTO classification; {} Mapped / {} Pending \
				 / {} Allow = {} sites.",
				DTOMapped, DTOPending, DTOAllow, DTOSites,
			),
		},
		Source {
			ID:String::from("Mountain.Transport.Manifest"),

			Kind:String::from("GeneratedTable"),

			Path:String::from(TransportManifest),

			Rows:TransportEntries,

			Role:format!(
				"Generated transport manifest; {} entries, {} channels, {} \
				 classified.",
				TransportEntries, TransportChannels, TransportClassified,
			),
		},
		Source {
			ID:String::from("Water.VineRoute"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(VineRoute),

			Rows:VineRoutes,

			Role:format!("Authored Vine route table; {} routes.", VineRoutes),
		},
		Source {
			ID:String::from("Water.CocoonRoute"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(CocoonRoute),

			Rows:CocoonPolicies,

			Role:format!(
				"Authored Cocoon route policy table; {} rows.",
				CocoonPolicies,
			),
		},
		Source {
			ID:String::from("Water.WindRoute"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(WindRoute),

			Rows:WindPresets,

			Role:format!(
				"Authored Wind route presets; {} presets.",
				WindPresets
			),
		},
		Source {
			ID:String::from("Water.RouteRecord"),

			Kind:String::from("AuthoredTable"),

			Path:String::from(RouteRecord),

			Rows:RouteTransports,

			Role:format!(
				"Authored Water route matrix; {} transports.",
				RouteTransports,
			),
		},
	];

	let Candidates:Vec<Candidate> = vec![
		Candidate {
			ID:String::from("ModuleTree.VSCodeAPI"),

			Declaration:String::from("VSCodeAPI module tree"),

			Path:String::from(
				"Element/Mountain/Configuration/Source/Library.rs",
			),

			Rows:VSCodeApiFiles.len(),

			DerivedFrom:vec![
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
				String::from(GeneratedSurfaces),
			],

			Candidate:String::from("Grammar::ModuleTree!"),

			Owner:String::from("Maintain"),

			Status:format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, {} unique \
				 missing (NATIVE duplicates excluded)",
				VSCodeApiFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeApiFiles.len()),
			),
		},
		Candidate {
			ID:String::from("ModuleTree.ExtHostRPC"),

			Declaration:String::from("ExtHostRPC module tree"),

			Path:String::from(
				"Element/Mountain/Configuration/Source/Library.rs",
			),

			Rows:ExtHostFiles.len(),

			DerivedFrom:vec![
				String::from(
					"Element/Mountain/Configuration/Source/ExtHostRPC",
				),
				String::from(GeneratedSurfaces),
			],

			Candidate:String::from("Grammar::ModuleTree!"),

			Owner:String::from("Maintain"),

			Status:format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, {} missing",
				ExtHostFiles.len(),
				GenExtHost.len().saturating_sub(ExtHostFiles.len()),
			),
		},
		Candidate {
			ID:String::from("ModuleTree.VSCode"),

			Declaration:String::from("VSCode module tree"),

			Path:String::from(
				"Element/Mountain/Configuration/Source/VSCode.rs",
			),

			Rows:VSCodeFiles.len(),

			DerivedFrom:vec![String::from(
				"Element/Mountain/Configuration/Source/VSCode",
			)],

			Candidate:String::from("Grammar::ModuleTree!"),

			Owner:String::from("Maintain"),

			Status:format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, 0 missing",
				VSCodeFiles.len(),
			),
		},
		Candidate {
			ID:String::from("Tile.TILES"),

			Declaration:format!("Manual tile registry TILES[{Tiles}]"),

			Path:String::from(Tile),

			Rows:Tiles,

			DerivedFrom:vec![
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
				String::from(
					"Element/Mountain/Configuration/Source/ExtHostRPC",
				),
				String::from("Element/Water/Override/Water/Overrides.rs"),
				String::from(GeneratedSurfaces),
			],

			Candidate:String::from(
				"Derive from ModuleTree::Implemented plus override Native rows",
			),

			Owner:String::from("Mountain"),

			Status:format!(
				"Candidate; still hand-authored; {} = {} VSCodeAPI files + {} \
				 ExtHostRPC method tile; override Native rows {} are a subset",
				Tiles,
				VSCodeApiFiles.len(),
				ExtHostFiles.len(),
				OverrideNative,
			),
		},
		Candidate {
			ID:String::from("ReversePolicy"),

			Declaration:format!(
				"RouteKeyGroups {} / RouteBindings {} / RouteKindOverrides {} \
				 / LegacyAlias {}",
				PolicyKeys, PolicyBindings, PolicyKinds, PolicyAliases,
			),

			Path:String::from(ReversePolicy),

			Rows:ReverseKeys.len(),

			DerivedFrom:vec![
				String::from(RestProxies),
				String::from("Element/Rest/Generated/Fact/schemas.json"),
				String::from("Mountain/Vine sender scan"),
			],

			Candidate:String::from(
				"Derive::Reverse (partially derived; audit-only exports \
				 UnmappedProtocolMethods 3, ProtocolShapeAliases 1)",
			),

			Owner:String::from("Cocoon"),

			Status:String::from("Authored policy; partially derived"),
		},
		Candidate {
			ID:String::from("Relay.MethodTable"),

			Declaration:format!("MethodTable {} entries", RelayPairs),

			Path:String::from(Relay),

			Rows:RelayRows,

			DerivedFrom:vec![
				String::from(MainContext),
				String::from(EffectClaims),
			],

			Candidate:String::from(
				"Derive from MainContext shapes/methods plus claims; \
				 Derive::Relay validates",
			),

			Owner:String::from("Cocoon"),

			Status:String::from("Candidate; hand-authored with allowlist"),
		},
		Candidate {
			ID:String::from("Common.Channel"),

			Declaration:format!("DefineChannels! {} wires", ChannelWires.len(),),

			Path:String::from(Channel),

			Rows:ChannelWires.len(),

			DerivedFrom:vec![
				String::from(RestChannels),
				String::from(HandlerRegistry),
				String::from(DispatchMatch),
				String::from(StoreVocabulary),
			],

			Candidate:String::from(
				"Authored wire source; Wind/Sky mirrors generated by Codegen \
				 Sync; handler scan plus DispatchMatch coverage classifies wires",
			),

			Owner:String::from("Common"),

			Status:format!(
				"Authored source; {} handler-backed Implemented + {} \
				 dispatch-covered Authored ({} prefix / {} exact / {} constant \
				 / {} entry); {} unmatched",
				ChannelWithHandler,
				ChannelPrefix + ChannelExact + ChannelConstant + ChannelEntry,
				ChannelPrefix,
				ChannelExact,
				ChannelConstant,
				ChannelEntry,
				ChannelUnmatched,
			),
		},
		Candidate {
			ID:String::from("Common.SkyEvent"),

			Declaration:format!("DefineSkyEvents! {} wires", SkyWires.len(),),

			Path:String::from(SkyEvent),

			Rows:SkyWires.len(),

			DerivedFrom:vec![
				String::from(SkyChannels),
				String::from("Derive::SkyChannel emitter scan"),
			],

			Candidate:String::from(
				"Derive from emitter scan (Derive::SkyChannel)",
			),

			Owner:String::from("Common"),

			Status:format!(
				"Authored source; {} wires join {} SkyChannels rows; SkyChannels \
				 generated",
				SkyWires.len(),
				SkyRows.len(),
			),
		},
		Candidate {
			ID:String::from("Mountain.DispatchMatch"),

			Declaration:String::from("Wind IPC routing arms"),

			Path:String::from(
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
				 DispatchMatch.rs",
			),

			Rows:DispatchPrefixes.len() + DispatchLiterals.len(),

			DerivedFrom:vec![
				String::from(EffectClaims),
				String::from(HandlerRegistry),
				String::from(Channel),
				String::from(StoreVocabulary),
			],

			Candidate:String::from("Derive arms from claims/handlers/channels"),

			Owner:String::from("Mountain"),

			Status:format!(
				"Candidate; still hand-authored; {} prefix guards + {} exact \
				 literals parsed; covers {} non-handler Channel wires ({} \
				 unmatched)",
				DispatchPrefixes.len(),
				DispatchLiterals.len(),
				ChannelPrefix + ChannelExact + ChannelConstant + ChannelEntry,
				ChannelUnmatched,
			),
		},
		Candidate {
			ID:String::from("Water.Overrides"),

			Declaration:format!(
				"{} authored override rows",
				OverrideRows.len(),
			),

			Path:String::from("Element/Water/Override/Water/Overrides.rs"),

			Rows:OverrideRows.len(),

			DerivedFrom:vec![
				String::from(RestSurfaces),
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
			],

			Candidate:String::from(
				"Derive provider classification from Rest surfaces + manual tile \
				 scan",
			),

			Owner:String::from("Water"),

			Status:format!(
				"Authored source; {} = {} Discard / {} Native / {} Relay / {} \
				 Passthrough; {} Relay rows shadowed by manual tiles; mirrored \
				 to Override/Water/Surfaces.rs",
				OverrideRows.len(),
				OverrideDiscard,
				OverrideNative,
				OverrideRelay,
				OverridePassthrough,
				ShadowedRelay,
			),
		},
		Candidate {
			ID:String::from("Maintain.Codegen.Reverse"),

			Declaration:String::from("RenderPolicy RouteFacts splice"),

			Path:String::from(
				"Element/Maintain/Configuration/Source/Codegen/Generator/Reverse.rs",
			),

			Rows:ReverseRows.len(),

			DerivedFrom:vec![String::from("Derive::Reverse rows")],

			Candidate:String::from("tsrs render path"),

			Owner:String::from("Cocoon"),

			Status:String::from(
				"Completed; splice replaced by tsrs pipeline; \
				 ReverseRoutes 688 rows preserved",
			),
		},
	];

	let States:Vec<StateRow> = vec![
		StateRow {
			Name:String::from("Authored"),

			Meaning:String::from(
				"Declared by hand in an authoritative table (override row, wire \
				 registry, policy) with no derived origin.",
			),
		},
		StateRow {
			Name:String::from("Derived"),

			Meaning:String::from(
				"Derived from a fact source (Rest fact, effect claim, generated \
				 route) with no dispatch decision yet.",
			),
		},
		StateRow {
			Name:String::from("Generated"),

			Meaning:String::from(
				"Produced by a generator (Water/Maintain) but not yet bound to a \
				 provider.",
			),
		},
		StateRow {
			Name:String::from("Implemented"),

			Meaning:String::from(
				"A concrete handler, dispatch row, route or wire is present.",
			),
		},
		StateRow {
			Name:String::from("Relay"),

			Meaning:String::from(
				"Forwarded across a process/transport boundary (Cocoon reverse \
				 route, Vine relay, MainThread relay).",
			),
		},
		StateRow {
			Name:String::from("Native"),

			Meaning:String::from(
				"Served by a manual Mountain tile (VSCodeAPI/ExtHostRPC tile or \
				 generated Native handler).",
			),
		},
		StateRow {
			Name:String::from("Discard"),

			Meaning:String::from(
				"Intentionally acknowledged without a side effect.",
			),
		},
		StateRow {
			Name:String::from("Passthrough"),

			Meaning:String::from(
				"Forwarded generically by the Passthrough relay tile with no \
				 dedicated override.",
			),
		},
		StateRow {
			Name:String::from("Missing"),

			Meaning:String::from(
				"Declared by a fact/table but no handler, provider or dispatch row \
				 covers it.",
			),
		},
		StateRow {
			Name:String::from("InFlight"),

			Meaning:String::from(
				"Overlay: an active change owns the file; \
				 derived state is retained.",
			),
		},
		StateRow {
			Name:String::from("Verified"),

			Meaning:String::from(
				"Static evidence paths exist and counts agree with the sources \
				 after the owning task completes.",
			),
		},
	];

	let Transitions:Vec<Transition> = vec![
		Transition {
			From:String::from("Authored"),

			Event:String::from("Emit"),

			To:String::from("Generated"),

			Guard:String::from(
				"A generator emits a row from the authored table.",
			),
		},
		Transition {
			From:String::from("Derived"),

			Event:String::from("Emit"),

			To:String::from("Generated"),

			Guard:String::from("A generator emits a row from the fact."),
		},
		Transition {
			From:String::from("Generated"),

			Event:String::from("Bind(Native)"),

			To:String::from("Native"),

			Guard:String::from(
				"Generated or override provider is Native and a manual tile or \
				 Native handler exists.",
			),
		},
		Transition {
			From:String::from("Generated"),

			Event:String::from("Bind(Relay)"),

			To:String::from("Relay"),

			Guard:String::from("Generated or override provider is Relay."),
		},
		Transition {
			From:String::from("Generated"),

			Event:String::from("Bind(Discard)"),

			To:String::from("Discard"),

			Guard:String::from("Override provider is Discard."),
		},
		Transition {
			From:String::from("Generated"),

			Event:String::from("Bind(Passthrough)"),

			To:String::from("Passthrough"),

			Guard:String::from(
				"Generated provider is Passthrough with no override.",
			),
		},
		Transition {
			From:String::from("Authored"),

			Event:String::from("Bind"),

			To:String::from("Implemented"),

			Guard:String::from(
				"A hand tile, handler, route or wire serves the row.",
			),
		},
		Transition {
			From:String::from("Derived"),

			Event:String::from("Bind"),

			To:String::from("Implemented"),

			Guard:String::from(
				"A dispatch row, handler or route serves the row.",
			),
		},
		Transition {
			From:String::from("Implemented"),

			Event:String::from("Classify"),

			To:String::from("Native|Relay|Discard|Passthrough"),

			Guard:String::from(
				"The provider table classifies the implementation mechanism.",
			),
		},
		Transition {
			From:String::from("Authored"),

			Event:String::from("NoProvider"),

			To:String::from("Missing"),

			Guard:String::from(
				"No generated row, override, tile, handler or route covers the row.",
			),
		},
		Transition {
			From:String::from("Derived"),

			Event:String::from("NoProvider"),

			To:String::from("Missing"),

			Guard:String::from(
				"No handler or dispatch row covers the row (e.g. RPC gap).",
			),
		},
		Transition {
			From:String::from("Generated"),

			Event:String::from("NoProvider"),

			To:String::from("Missing"),

			Guard:String::from(
				"No provider row covers the row (e.g. RPC gap).",
			),
		},
		Transition {
			From:String::from("Any"),

			Event:String::from("ChangeTouch"),

			To:String::from("InFlight"),

			Guard:String::from(
				"An active change scope contains the row path; derived state \
				 is retained.",
			),
		},
		Transition {
			From:String::from("InFlight"),

			Event:String::from("ChangeComplete"),

			To:String::from("Verified"),

			Guard:String::from(
				"Owning task completes and static evidence paths/counts agree.",
			),
		},
		Transition {
			From:String::from("Verified"),

			Event:String::from("Drift"),

			To:String::from("Derived"),

			Guard:String::from(
				"A source table changes or evidence path disappears; re-derive.",
			),
		},
		Transition {
			From:String::from("Missing"),

			Event:String::from("Implement"),

			To:String::from("Implemented"),

			Guard:String::from("A handler, provider or dispatch row is added."),
		},
	];

	let Invariants:Vec<String> = vec![
		String::from("Every Row has a Path that exists in the working tree."),
		String::from(
			"Water surfaces merge by Surface: override row wins over generated \
			 row; one effective row per surface.",
		),
		String::from(
			"Every RPC gap is Missing until a dispatch row exists for its shape.",
		),
		String::from(
			"InFlight is an overlay; it never hides the derived State, Provider \
			 or Stage.",
		),
		String::from(
			"Verified implies every evidence path exists and every pin agrees \
			 with its source.",
		),
		String::from(
			"No state list is duplicated in the ledger: rows are derived from \
			 Rest/Water/Mountain/Cocoon/Common/Sky tables.",
		),
	];

	let Missing:Vec<String> = Rows
		.iter()
		.filter(|Each| Each.State == "Missing")
		.map(|Each| Each.ID.clone())
		.collect();

	let VscodeNative = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Native"
		})
		.count();

	let VscodeRelay = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Relay"
		})
		.count();

	let VscodeDiscard = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Discard"
		})
		.count();

	let VscodePassthrough = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/")
				&& Provider.as_str() == "Passthrough"
		})
		.count();

	let VscodeImplOverride = VSCodeApiFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(_, Stage, _)| Stage == "Authored")
				.unwrap_or(false)
		})
		.count();

	let VscodeImplNative = VSCodeApiFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(Provider, ..)| Provider.as_str() == "Native")
				.unwrap_or(false)
		})
		.count();

	let VscodeImplRelay = VSCodeApiFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(Provider, ..)| Provider.as_str() == "Relay")
				.unwrap_or(false)
		})
		.count();

	Pins.insert(
		String::from("Water.Surfaces.VSCodeAPI.Rows"),
		Effective
			.keys()
			.filter(|Surface| Surface.starts_with("VSCodeAPI/"))
			.count(),
	);

	Pins.insert(String::from("Water.Surfaces.VSCodeAPI.Native"), VscodeNative);

	Pins.insert(String::from("Water.Surfaces.VSCodeAPI.Relay"), VscodeRelay);

	Pins.insert(
		String::from("Water.Surfaces.VSCodeAPI.Discard"),
		VscodeDiscard,
	);

	Pins.insert(
		String::from("Water.Surfaces.VSCodeAPI.Passthrough"),
		VscodePassthrough,
	);

	Pins.insert(
		String::from("Water.Surfaces.VSCodeAPI.DispatchedNative"),
		Rows.iter()
			.filter(|Each| {
				Each.Kind == "Surface"
					&& Each.ID.starts_with("VSCodeAPI/")
					&& Each.State == "Native"
			})
			.count(),
	);

	Pins.insert(
		String::from("Water.Surfaces.VSCodeAPI.DispatchedRelay"),
		Rows.iter()
			.filter(|Each| {
				Each.Kind == "Surface"
					&& Each.ID.starts_with("VSCodeAPI/")
					&& Each.State == "Relay"
			})
			.count(),
	);

	let CompletedTasks:Vec<Completed> = vec![
		Completed {
			Task:String::from("Relay/Reverse completeness"),

			Note:String::from(
				"Relay/Reverse completeness: ReverseRoutes 688/347/341/684; \
				 Relay MethodTable 67; policy audit exports 3/1.",
			),
		},
		Completed {
			Task:String::from("Debug/Tasks dispatch"),

			Note:String::from(
				"Debug/Tasks dispatch arms deduped; EffectClaims 659 and \
				 HandlerRegistry 287 unchanged.",
			),
		},
		Completed {
			Task:String::from(
				"Chat/LM/Notebooks/Testing/Comments/Auth defaults",
			),

			Note:String::from(
				"Chat/LM/Notebooks/Testing/Comments/Auth defaults; MainThread \
				 565 dispatch rows.",
			),
		},
		Completed {
			Task:String::from("SCM/Terminal/Search/FS/Watcher/Git"),

			Note:String::from(
				"SCM/Terminal/Search/FS/Watcher/Git dedup; DispatchMatch family \
				 arms updated.",
			),
		},
		Completed {
			Task:String::from(
				"WindowUI/Config/Keybinding/Webview/TreeView/UI/Commands",
			),

			Note:String::from(
				"WindowUI/Config/Keybinding/Webview/TreeView/UI/Commands \
				 coverage; overrides preserved.",
			),
		},
		Completed {
			Task:String::from("VSCodeAPI Passthrough conversion"),

			Note:String::from(
				"VSCodeAPI Passthrough converted to Native/Relay; override 195 \
				 = 108/46/41; TILES 51; VSCodeAPI files 50.",
			),
		},
		Completed {
			Task:String::from("RendererService gRPC surface"),

			Note:String::from(
				"RendererService gRPC surface added; not a ledger row source.",
			),
		},
		Completed {
			Task:String::from("ModuleTree procedural derivation"),

			Note:String::from(
				"Grammar::ModuleTree! procedural derivation; ModuleTree unique \
				 counts 50/173, 1/171, 11/0.",
			),
		},
		Completed {
			Task:String::from("Initial implementation ledger"),

			Note:String::from(
				"Initial ImplementationState ledger and state machine.",
			),
		},
		Completed {
			Task:String::from("ReverseRoutes/MainContext conversion"),

			Note:String::from(
				"ReverseRoutes/MainContext tsrs conversion; 688 rows, 89 \
				 shapes/565 methods preserved.",
			),
		},
		Completed {
			Task:String::from("isNewAppInstall Native tile"),

			Note:String::from(
				"VSCodeAPI/env/isNewAppInstall Native tile; TILES 51; override \
				 partition 108/46/41.",
			),
		},
		Completed {
			Task:String::from("isNewAppInstall semantics alignment"),

			Note:String::from(
				"isNewAppInstall tile/InitData semantics aligned; \
				 VSCodeAPI/env/isNewAppInstall row no longer InFlight.",
			),
		},
		Completed {
			Task:String::from("ModuleTree SurfaceRows dedup"),

			Note:String::from(
				"Grammar::ModuleTree! SurfaceRows dedup; ModuleTree 50/173, \
				 1/171, 11/0.",
			),
		},
		Completed {
			Task:String::from("Common Transport manifest model"),

			Note:String::from(
				"Common Transport manifest model and validation (Entry/Channel \
				 types, Validate/Lookup).",
			),
		},
		Completed {
			Task:String::from("Mountain transport-neutral renderer seam"),

			Note:String::from(
				"Mountain transport-neutral RendererAdapter seam and emitter \
				 port; Tauri behavior preserved.",
			),
		},
		Completed {
			Task:String::from("Sync table emitters"),

			Note:String::from(
				"Sync table emitters converted to tsrs/OXC; Channel 572 \
				 preserved; SkyEvent/SkyChannels 186 at conversion time (184 \
				 after first dead-channel removal; 182 after terminal \
				 removal).",
			),
		},
		Completed {
			Task:String::from(
				"Services/Contract/Identity/Tier/SwallowRules emitters",
			),

			Note:String::from(
				"Services/Contract/Identity/Tier/SwallowRules converted to \
				 tsrs/OXC; Services.d.ts regeneration follow-up remains.",
			),
		},
		Completed {
			Task:String::from("Transport manifest generator"),

			Note:String::from(
				"Transport manifest generator; 2125 entries / 266 channels / \
				 717 classified at generation time (2123 after first \
				 dead-channel removal; 2121 after terminal removal); \
				 Verb::Transport and Generation.json row.",
			),
		},
		Completed {
			Task:String::from("Coverage expansion sync/verify"),

			Note:String::from(
				"Coverage sync/verify; VSCodeAPI 223 = 74/41/108/0, TILES 51, \
				 MainThread 565, pins unchanged.",
			),
		},
		Completed {
			Task:String::from("Coverage expansion gate"),

			Note:String::from(
				"Coverage expansion gate completed after coverage, VSCodeAPI, \
				 isNewAppInstall and sync work.",
			),
		},
		Completed {
			Task:String::from("tsrs validation integration"),

			Note:String::from(
				"tsrs type-check gate wired into TS generation validation \
				 (Machine/Table/Eliminate/Gate TypeScriptValidity).",
			),
		},
		Completed {
			Task:String::from("Water Emit tables/SurfaceTree conversion"),

			Note:String::from(
				"Water Emit tables/SurfaceTree converted to tsrs/OXC; \
				 MainContext.ts regeneration follow-up remains.",
			),
		},
		Completed {
			Task:String::from("OXC/tsrs audit"),

			Note:String::from(
				"OXC/tsrs audit; hand-rolled TS parse/print sites inventoried \
				 for follow-up tasks.",
			),
		},
		Completed {
			Task:String::from("gRPC client codec/bridge"),

			Note:String::from(
				"Shared gRPC Codec, MountainDispatch, GrpcChannelClient and Sky \
				 RendererBridge; Tauri default preserved.",
			),
		},
		Completed {
			Task:String::from("VineGRPCWeb route variant"),

			Note:String::from(
				"VineGRPCWeb route variant; 23 presets, 39 profiles, 80 \
				 Vine/Cocoon, 25 Wind, Route 176/1175/961/1080.",
			),
		},
		Completed {
			Task:String::from("Implementation ledger refresh"),

			Note:String::from(
				"Prior implementation ledger refresh; snapshot pins and \
				 InFlight/Completed baseline.",
			),
		},
		Completed {
			Task:String::from("Generation Effect interpreter"),

			Note:String::from(
				"Store Generation Effect interpreter wired into Eliminate and \
				 Maintain Codegen Emit/Eliminated.",
			),
		},
		Completed {
			Task:String::from("Exchange generation catalog"),

			Note:String::from(
				"Exchange Generation catalog; 31 generators / 88 outputs / 4 \
				 owners / 4 Registered / 1 Migrated / 26 Legacy.",
			),
		},
		Completed {
			Task:String::from("OXC output reconciliation"),

			Note:String::from(
				"OXC AST/codegen rendering restored; committed Services.d.ts \
				 and MainContext.ts regeneration follow-ups documented.",
			),
		},
		Completed {
			Task:String::from("Codegen DTO"),

			Note:String::from(
				"Codegen DTO; 26 families / 207 names / 52 outputs; 22 Mapped \
				 / 61 Pending / 26 Allow = 109 sites.",
			),
		},
		Completed {
			Task:String::from("Water Core/Extension/Store TS conversion"),

			Note:String::from(
				"Water Core SurfaceTable, Water Extension Synthetic and Store \
				 Swallow_Map_Text converted to tsrs/OXC.",
			),
		},
		Completed {
			Task:String::from("Rest Schema fixtures/structured params"),

			Note:String::from(
				"Rest Schema fixtures and structured Method params converted \
				 to OXC/tsrs.",
			),
		},
		Completed {
			Task:String::from("Style/Blank OXC + parse boundary"),

			Note:String::from(
				"Style/Blank OXC lexer replacement and Syntactic parse boundary \
				 unified.",
			),
		},
		Completed {
			Task:String::from("tsrs naming rework"),

			Note:String::from(
				"tsrs naming rework; zero legacy compiler-name occurrences \
				 remain in Element, Substrate and Documentation.",
			),
		},
		Completed {
			Task:String::from("gRPC transport sync/verify"),

			Note:String::from(
				"gRPC sync/verify; Route 176/1175/961/1080/23/39/80/25 and \
				 Transport 2125/266/717 at verification time; 2123/266/717 \
				 after first dead-channel removal; 2121/266/717 after terminal \
				 removal.",
			),
		},
		Completed {
			Task:String::from("Coverage and residuals sync/verification"),

			Note:String::from(
				"Coverage and residuals sync/verify; deliverables re-checked, backlog \
				 and docs/pins synced.",
			),
		},
		Completed {
			Task:String::from(
				"SkyEvent/SkyChannels provenance and dead-channel removal",
			),

			Note:String::from(
				"SkyEvent/SkyChannels 184, Transport 2123/266/717, Channel 572 \
				 at that time (later 182/2121 after terminal dead-channel \
				 removal); dead-channel rows removed and provenance updated.",
			),
		},
		Completed {
			Task:String::from("Generation architecture sync/verification"),

			Note:String::from(
				"Generation architecture sync/verify: zero legacy compiler-name \
				 occurrences; zero Hosted::TS/Template; zero direct Parser::new \
				 in Element; Generation 31/87/4/1/26, SpliceAllow 22 explicit \
				 sources; DTO typed rewrite Migrated/tsrs; \
				 TypeScriptValidity directory walk; Exchange 31/87/4/1/26/5; \
				 DTO 26/207/52/22/61/26/109; SkyEvent/SkyChannels 182; Transport \
				 2121/266/717; Channel 572; Reverse 688/347/341/684; \
				 HandlerRegistry 287; EffectClaims 659/645/388; TILES 51; \
				 override 108/46/41; Route 176/1175/961; MainContext 89/565; \
				 Total 3757.",
			),
		},
	];

	let Verification = Verification {
		Mode:String::from(
			"Static only: no cargo/build/test/git/Target/process checks.",
		),

		Checked:vec![
			String::from(
				"Re-read Water Generated/Water/Surfaces.rs, \
				 Override/Water/Surfaces.rs, RPC.rs, Route.rs, MainContext.ts \
				 and Water/Emit/Summary.json.",
			),
			String::from(
				"Re-read Common Channel.rs, SkyEvent.rs, SkyChannels.ts, \
				 HandlerRegistry.json, EffectClaims.rs, ReverseRoutes.ts, \
				 Relay.ts, ReversePolicy.ts and Tile.rs.",
			),
			String::from(
				"Re-read Rest facts surfaces.json, proxies.json, services.json, \
				 channels.json, events.json.",
			),
			String::from(
				"Re-read Mountain DispatchMatch.rs, Binary/IPC/Message/InvokeCommand.rs \
				 and Substrate/Store/Source/Foundation/Vocabulary.rs; parsed prefix guards, \
				 exact arm literals and Store::Foundation::Vocabulary::IPC constants for \
				 Channel coverage.",
			),
			format!(
				"Cross-checked completed areas; no active changes; override \
				 195 = {} Discard / {} Native / {} Relay / {} \
				 Passthrough; TILES {}; VSCodeAPI files {}; ModuleTree 50/173, \
				 1/171, 11/0.",
				OverrideDiscard,
				OverrideNative,
				OverrideRelay,
				OverridePassthrough,
				Tiles,
				VSCodeApiFiles.len(),
			),
			format!(
				"Cross-checked Route counts: {} valid rows of {} total, {} \
				 invalid; {} combinations ({} valid / {} invalid), {} profiles, \
				 {} overlays, {} routes, {} gate; {} reverse artifacts.",
				RouteRows,
				SummaryCount("total"),
				SummaryCount("invalid"),
				SummaryCount("combinations"),
				SummaryCount("combinationsValid"),
				SummaryCount("combinationsInvalid"),
				SummaryCount("profiles"),
				SummaryCount("overlays"),
				SummaryCount("routes"),
				SummaryCount("gate"),
				ReverseArtifacts,
			),
			format!(
				"Cross-checked Channel coverage: {} wires = {} handler-backed + \
				 {} dispatch-covered ({} prefix / {} exact / {} constant / {} \
				 entry); {} unmatched.",
				ChannelWires.len(),
				ChannelWithHandler,
				ChannelPrefix + ChannelExact + ChannelConstant + ChannelEntry,
				ChannelPrefix,
				ChannelExact,
				ChannelConstant,
				ChannelEntry,
				ChannelUnmatched,
			),
			String::from(
				"Re-read Maintain/Model/Generation.json, \
				 Exchange/Configuration/Generated/Generation.json, Common and \
				 Mountain DTO manifests, \
				 Mountain/Configuration/Generated/Transport/Manifest.rs and the \
				 Vine/Cocoon/Wind route tables.",
			),
			String::from(
				"Confirmed zero legacy compiler-name occurrences remain in \
				 Element, Substrate and Documentation; tsrs naming is used for \
				 the renderer/gate pipeline.",
			),
		],

		Findings:vec![
			String::from(
				"ModuleTree! SurfaceRows deduplicates by Surface: the 28 NATIVE \
				 handler rows repeat SURFACES rows, so VSCodeAPI counts 223 \
				 unique Water rows, 50 implemented and 173 missing; ExtHostRPC \
				 1 / 171; VSCode 11 / 0.",
			),
			format!(
				"Finding 2 fixed: the three override Relay rows with manual \
				 tiles (VSCodeAPI/workspace/applyEdit, openTextDocument, \
				 saveAll) dispatch through the manual tile layer, which \
				 precedes Override; the override Relay rows are unreachable. \
				 Rows are classified Native; table providers remain {} Native \
				 / {} Relay / {} Discard / {} Passthrough, of which {} Relay \
				 rows are shadowed, so dispatched VSCodeAPI is {} Native / {} \
				 Relay / {} Discard / {} Passthrough.",
				VscodeNative,
				VscodeRelay,
				VscodeDiscard,
				VscodePassthrough,
				ShadowedRelay,
				VscodeNative + ShadowedRelay,
				VscodeRelay.saturating_sub(ShadowedRelay),
				VscodeDiscard,
				VscodePassthrough,
			),
			format!(
				"Finding 3 fixed: {} Channel wires = {} HandlerRegistry-backed \
				 Implemented + {} Authored covered by DispatchMatch ({} prefix, \
				 {} exact, {} Store::Foundation::Vocabulary::IPC constant, {} invoke \
				 entry) + {} unmatched. No Channel wire is Missing; \
				 MountainIPCInvoke is the Tauri invoke entry \
		(Binary/IPC/Message/InvokeCommand.rs), not an unmatched wire.",
				ChannelWires.len(),
				ChannelWithHandler,
				ChannelPrefix + ChannelExact + ChannelConstant + ChannelEntry,
				ChannelPrefix,
				ChannelExact,
				ChannelConstant,
				ChannelEntry,
				ChannelUnmatched,
			),
			format!(
				"Water surfaces: generated {} = {} Native / {} Passthrough; \
				 override {} = {} Discard / {} Native / {} Relay / {} \
				 Passthrough; effective VSCodeAPI {} = {} Native / {} Relay / \
				 {} Discard / {} Passthrough; ExtHostRPC {} Passthrough; Node 7 \
				 Passthrough; {} RPC gaps Missing.",
				GeneratedRows.len(),
				GeneratedNative,
				GeneratedPassthrough,
				OverrideRows.len(),
				OverrideDiscard,
				OverrideNative,
				OverrideRelay,
				OverridePassthrough,
				Effective
					.keys()
					.filter(|Surface| Surface.starts_with("VSCodeAPI/"))
					.count(),
				VscodeNative,
				VscodeRelay,
				VscodeDiscard,
				VscodePassthrough,
				GenExtHost.len(),
				Gaps.len(),
			),
			format!(
				"{} generated NATIVE surfaces equal the {} Native rows in \
				 SURFACES (set equality verified).",
				NativeSet.len(),
				GeneratedNative,
			),
			format!(
				"VSCodeAPI tiles: {} files = {} override Native + {} override \
				 Relay (shadowed) + {} generated Native \
				 (workspace/getConfiguration); TILES {} = {} VSCodeAPI + {} \
				 ExtHostRPC method tile; unique tile-missing {}.",
				VSCodeApiFiles.len(),
				VscodeImplNative,
				VscodeImplRelay,
				VSCodeApiFiles.len().saturating_sub(VscodeImplOverride),
				Tiles,
				VSCodeApiFiles.len(),
				ExtHostFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeApiFiles.len()),
			),
			format!(
				"Route counts: {} valid rows of {} total, {} invalid; {} \
				 combinations ({} valid / {} invalid), {} presets, {} \
				 profiles, {} overlays, {} routes, {} gate; {} Vine / {} Cocoon \
				 routes, {} Wind presets, {} transports; {} reverse artifacts.",
				RouteRows,
				SummaryCount("total"),
				SummaryCount("invalid"),
				SummaryCount("combinations"),
				SummaryCount("combinationsValid"),
				SummaryCount("combinationsInvalid"),
				RoutePresets,
				SummaryCount("profiles"),
				SummaryCount("overlays"),
				SummaryCount("routes"),
				SummaryCount("gate"),
				VineRoutes,
				CocoonPolicies,
				WindPresets,
				RouteTransports,
				ReverseArtifacts,
			),
			format!(
				"Generation registry: {} generators, {} outputs, {} owners, {} \
				 Registered / {} Migrated / {} Legacy; {} rows use the tsrs \
				 renderer. \
				 Maintain.Codegen.DTO is Migrated and \
				 Maintain.Codegen.Transport is registered.",
				GenerationRows,
				GenerationOutputs,
				GenerationOwners,
				GenerationCount("Registered"),
				GenerationCount("Migrated"),
				GenerationCount("Legacy"),
				GenerationTsrs,
			),
			format!(
				"Exchange generation catalog: {} generators, {} outputs, {} \
				 owners, {} Registered / {} Migrated / {} Legacy.",
				ExchangeCount("generators"),
				ExchangeCount("outputs"),
				ExchangeCount("owners"),
				ExchangeCount("registered"),
				ExchangeCount("migrated"),
				ExchangeCount("legacy"),
			),
			format!(
				"DTO: {} families / {} names / {} outputs; {} Mapped / {} \
				 Pending / {} Allow = {} sites.",
				DTOFamilyCount,
				DTONames,
				DTOOutputs,
				DTOMapped,
				DTOPending,
				DTOAllow,
				DTOSites,
			),
			format!(
				"Transport manifest: {} entries, {} channels, {} classified \
				 source rows.",
				TransportEntries, TransportChannels, TransportClassified,
			),
			String::from(
				"tsrs naming: zero legacy compiler-name occurrences remain in \
				 Element, Substrate and Documentation; the renderer/gate label \
				 is tsrs.",
			),
			String::from(
				"Committed-output regeneration follow-ups: Services.d.ts and \
				 MainContext.ts still carry the pre-OXC layout; rerun Maintain \
				 Codegen Services and Water Emit before comparing committed \
				 bytes (Maintain and Water READMEs; Codegen/Generator/Services.rs and \
				 Water/Emit/Source/Protocol/Cocoon.rs Limits).",
			),
			format!(
				"Relay MethodTable {} entries; DispatchMatch parsed {} prefix \
				 guards and {} exact arm literals; {} Store::Foundation::Vocabulary::IPC \
				 references resolve to {} wire constants.",
				RelayPairs,
				DispatchPrefixes.len(),
				DispatchLiterals.len(),
				VocabularyRefs(&DispatchText).len(),
				DispatchConstants.len(),
			),
			String::from(
				"ReversePolicy RouteFacts is generated and was not used as a \
				 derivation input; audit-only exports UnmappedProtocolMethods \
				 3 and ProtocolShapeAliases 1.",
			),
			format!(
				"InFlight: {} active changes; {} rows are InFlight ({} \
				 SkyEvent / {} Channel / {} RelayMethod / {} Route); \
				 Element-wide catch-all scopes are excluded from the row \
				 overlay.",
				InFlight.len(),
				InFlightCount,
				InFlightSky,
				InFlightChannel,
				InFlightRelay,
				InFlightRoute,
			),
			format!(
				"Gaps: {} RPC gaps remain Missing \
				 (ExtHostRPC/MainThreadInteractiveShape, \
				 MainThreadMeteredConnectionShape, MainThreadThemingShape); the \
				 ExtHostRPC tile is method-level \
				 (MainThreadCommandsShape/$executeCommand.rs) and does not map \
				 to a Water shape row, so {} shape rows have no shape-level \
				 tile; Common.Channel, Common.SkyEvent, Relay.MethodTable, \
				 DispatchMatch, Tile.TILES and Water.Overrides remain authored \
				 candidates; DispatchMatch coverage is a static text scan and \
				 does not follow helper routers.",
				Gaps.len(),
				GenExtHost.len().saturating_sub(ExtHostFiles.len()),
			),
		],
	};

	let Counts = Counts {
		Total:Rows.len(),

		ByState,

		ByStage,

		ByKind,

		ByProvider,

		InFlight:InFlightCount,

		Pins,
	};

	Ok(Ledger {
		Schema:String::from("Land.ImplementationState/1"),

		Basis:String::from(
			"Derived from Rest facts, Water generated/override tables, Mountain \
			 handler/claim tables, Cocoon reverse routes, Common channel/SkyEvent \
			 tables and the current source snapshot; static-only.",
		),

		Revision:String::from("working-tree"),

		States,

		Transitions,

		Invariants,

		Sources,

		ModuleTrees,

		Counts,

		Rows,

		Missing,

		InFlight:InFlight.to_vec(),

		Candidates,

		Verification,

		Completed:CompletedTasks,
	})
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Path::Water::GeneratedSurfaces::Const as GeneratedSurfaces;

use crate::Derive::Implementation::Path::Water::OverrideSurfaces::Const as OverrideSurfaces;

use crate::Derive::Implementation::Path::Water::Rpc::Const as Rpc;

use crate::Derive::Implementation::Path::Water::Route::Const as Route;

use crate::Derive::Implementation::Path::Cocoon::MainContext::Const as MainContext;

use crate::Derive::Implementation::Path::Mountain::HandlerRegistry::Const as HandlerRegistry;

use crate::Derive::Implementation::Path::Mountain::EffectClaims::Const as EffectClaims;

use crate::Derive::Implementation::Path::Cocoon::ReverseRoutes::Const as ReverseRoutes;

use crate::Derive::Implementation::Path::Common::SkyEvent::Const as SkyEvent;

use crate::Derive::Implementation::Path::Common::SkyChannels::Const as SkyChannels;

use crate::Derive::Implementation::Path::Common::Channel::Const as Channel;

use crate::Derive::Implementation::Path::Cocoon::ReversePolicy::Const as ReversePolicy;

use crate::Derive::Implementation::Path::Cocoon::Relay::Const as Relay;

use crate::Derive::Implementation::Path::Mountain::Tile::Const as Tile;

use crate::Derive::Implementation::Path::Mountain::TrackModel::Const as TrackModel;

use crate::Derive::Implementation::Path::Routes::WindSkyEvent::Const as WindSkyEvent;

use crate::Derive::Implementation::Path::Routes::WindChannel::Const as WindChannel;

use crate::Derive::Implementation::Path::Rest::RestSurfaces::Const as RestSurfaces;

use crate::Derive::Implementation::Path::Rest::RestProxies::Const as RestProxies;

use crate::Derive::Implementation::Path::Rest::RestServices::Const as RestServices;

use crate::Derive::Implementation::Path::Rest::RestChannels::Const as RestChannels;

use crate::Derive::Implementation::Path::Rest::RestEvents::Const as RestEvents;

use crate::Derive::Implementation::Path::Rest::RestSchemas::Const as RestSchemas;

use crate::Derive::Implementation::Path::Mountain::DispatchMatch::Const as DispatchMatch;

use crate::Derive::Implementation::Path::Common::StoreVocabulary::Const as StoreVocabulary;

use crate::Derive::Implementation::Path::Mountain::InvokeCommand::Const as InvokeCommand;

use crate::Derive::Implementation::Path::Water::WaterSummary::Const as WaterSummary;

use crate::Derive::Implementation::Path::Maintain::GenerationRegistry::Const as GenerationRegistry;

use crate::Derive::Implementation::Path::Maintain::ExchangeGeneration::Const as ExchangeGeneration;

use crate::Derive::Implementation::Path::Common::CommonDTO::Const as CommonDTO;

use crate::Derive::Implementation::Path::Maintain::MountainDTO::Const as MountainDTO;

use crate::Derive::Implementation::Path::Mountain::TransportManifest::Const as TransportManifest;

use crate::Derive::Implementation::Path::Routes::VineRoute::Const as VineRoute;

use crate::Derive::Implementation::Path::Cocoon::CocoonRoute::Const as CocoonRoute;

use crate::Derive::Implementation::Path::Routes::WindRoute::Const as WindRoute;

use crate::Derive::Implementation::Path::Water::RouteRecord::Const as RouteRecord;

use crate::Derive::Implementation::Record::State::StateRow::Struct as StateRow;

use crate::Derive::Implementation::Record::State::Transition::Struct as Transition;

use crate::Derive::Implementation::Record::Document::Source::Struct as Source;

use crate::Derive::Implementation::Record::Document::ModuleTree::Struct as ModuleTree;

use crate::Derive::Implementation::Record::State::Row::Struct as Row;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;

use crate::Derive::Implementation::Record::State::Completed::Struct as Completed;

use crate::Derive::Implementation::Record::State::Candidate::Struct as Candidate;

use crate::Derive::Implementation::Record::State::Verification::Struct as Verification;

use crate::Derive::Implementation::Record::State::Counts::Struct as Counts;

use crate::Derive::Implementation::Record::Document::Ledger::Struct as Ledger;

use crate::Derive::Implementation::Record::Table::RestSurfaceRow::Struct as RestSurfaceRow;

use crate::Derive::Implementation::Record::Table::RestProxyRow::Struct as RestProxyRow;

use crate::Derive::Implementation::Record::Table::Registry::Struct as Registry;

use crate::Derive::Implementation::Record::Table::ReverseRow::Struct as ReverseRow;

use crate::Derive::Implementation::Record::Table::SkyChannelRow::Struct as SkyChannelRow;

use crate::Derive::Implementation::Read::Read::Fn as Read;

use crate::Derive::Implementation::Read::Json::Fn as Json;

use crate::Derive::Implementation::Table::Table::Fn as Table;

use crate::Derive::Implementation::Table::Claims::Fn as Claims;

use crate::Derive::Implementation::Table::Wires::Fn as Wires;

use crate::Derive::Implementation::Read::JsonArray::Fn as JsonArray;

use crate::Derive::Implementation::Read::Section::Fn as Section;

use crate::Derive::Implementation::Read::Quoted::Fn as Quoted;

use crate::Derive::Implementation::Parse::Prefixes::Fn as Prefixes;

use crate::Derive::Implementation::Parse::ArmLiterals::Fn as ArmLiterals;

use crate::Derive::Implementation::Parse::Vocabulary::Fn as Vocabulary;

use crate::Derive::Implementation::Parse::VocabularyRefs::Fn as VocabularyRefs;

use crate::Derive::Implementation::Read::JsonValue::Fn as JsonValue;

use crate::Derive::Implementation::Parse::UsizeConst::Fn as UsizeConst;

use crate::Derive::Implementation::Parse::DeclaredLen::Fn as DeclaredLen;

use crate::Derive::Implementation::Parse::CountLines::Fn as CountLines;

use crate::Derive::Implementation::Surface::SurfaceFiles::Fn as SurfaceFiles;

use crate::Derive::Implementation::Surface::ManualTile::Fn as ManualTile;

use crate::Derive::Implementation::Surface::Mark::Fn as Mark;
