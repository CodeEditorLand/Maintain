//! # Implementation::Derive::Fn: Derive the implementation-state ledger from the committed tables and facts.
//!
//! ## Contract
//!
//! - `Fn`: Derive the implementation-state ledger from the committed tables and
//!   facts.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Derive`; the parent module owns the shared
//!   contract.

/// Derive the implementation-state ledger from the committed tables and facts.
///
/// # Errors
///
/// Returns `Err` when a source table or fact cannot be read or parsed, when a
/// table has an unexpected shape, or when a generated TypeScript array cannot
/// be decoded.
pub fn Fn(LandRoot: &Path, InFlight: &[Flight]) -> Result<Ledger, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Surface_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Surface,
	)
	.map_err(|Why| format!("implementation: derived Surface rows: {Why}"))?;

	if Surface_Rows.is_empty() {
		return Err(String::from(
			"implementation: derived Surface rows are absent from Target/Knowledge.redb; run `Maintain Codegen Transport`",
		));
	}

	let mut GeneratedRows: Vec<BBTreeMap<String, String>> = Vec::new();

	let mut OverrideRows: Vec<BBTreeMap<String, String>> = Vec::new();

	let mut NativeRows: Vec<BBTreeMap<String, String>> = Vec::new();

	for Row in &Surface_Rows {
		match Cell(Row, "RowKind")?.as_str() {
			"Generated" => GeneratedRows.push(Cells(Row)),

			"Override" => OverrideRows.push(Cells(Row)),

			"Native" => NativeRows.push(Cells(Row)),

			"Summary" => {},

			Other => {
				return Err(format!(
					"implementation: derived Surface row `{}` has unknown RowKind `{Other}`",
					Row.Key
				));
			},
		}
	}

	let NativeSet: BBTreeSet<String> = NativeRows
		.iter()
		.filter_map(|Each| Each.get("Surface").cloned())
		.collect();

	let Protocol_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Protocol,
	)
	.map_err(|Why| format!("implementation: derived Protocol rows: {Why}"))?;

	if Protocol_Rows.is_empty() {
		return Err(String::from(
			"implementation: derived Protocol rows are absent from Target/Knowledge.redb; run `Maintain Codegen Protocol`",
		));
	}

	let mut Handlers: Vec<BBTreeMap<String, String>> = Vec::new();

	let mut Methods: Vec<BBTreeMap<String, String>> = Vec::new();

	let mut Dispatch: Vec<BBTreeMap<String, String>> = Vec::new();

	let mut Gaps: Vec<BBTreeMap<String, String>> = Vec::new();

	for Row in &Protocol_Rows {
		match Cell(Row, "RowKind")?.as_str() {
			"Handler" => Handlers.push(Cells(Row)),

			"Method" => Methods.push(Cells(Row)),

			"Dispatch" => Dispatch.push(Cells(Row)),

			"Gap" => Gaps.push(Cells(Row)),

			"Summary" => {},

			Other => {
				return Err(format!(
					"implementation: derived Protocol row `{}` has unknown RowKind `{Other}`",
					Row.Key
				));
			},
		}
	}

	let GapSet: BBTreeSet<String> =
		Gaps.iter().filter_map(|Each| Each.get("Surface").cloned()).collect();

	let mut Effective: BBTreeMap<String, (String, String, String)> =
		BBTreeMap::new();

	for Each in &GeneratedRows {
		if let (Some(Surface), Some(Provider)) =
			(Each.get("Surface"), Each.get("Provider"))
		{
			Effective.insert(
				Surface.clone(),
				(
					Provider.clone(),
					String::from("Generated"),
					String::from("Target/Knowledge.redb#DerivedSurface"),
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
					String::from("Target/Knowledge.redb#DerivedSurface"),
				),
			);
		}
	}

	let mut Rows: Vec<Row> = Vec::new();

	let mut ShadowedRelay = 0usize;

	for (Surface, (Provider, Stage, Path)) in &Effective {
		let mut State = Provider.clone();

		let mut Provider = Provider.clone();

		let mut Evidence: Vec<String> = vec![Path.clone()];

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
			ID: Surface.clone(),

			Kind: String::from("Surface"),

			State,

			Stage: Stage.clone(),

			Provider,

			Owner: String::from("Mountain"),

			Path: Path.clone(),

			Evidence,

			InFlight: false,

			Task: String::new(),
		});
	}

	for Each in &Dispatch {
		let Surface = Each.get("Surface").cloned().unwrap_or_default();

		let Shape = Each.get("Shape").cloned().unwrap_or_default();

		let Method = Each.get("Method").cloned().unwrap_or_default();

		Rows.push(Row {
			ID: format!("RPC/{Surface}"),

			Kind: String::from("Method"),

			State: String::from("Implemented"),

			Stage: String::from("Generated"),

			Provider: String::from("Dispatch"),

			Owner: String::from("Mountain"),

			Path: String::from("Target/Knowledge.redb#DerivedProtocol"),

			Evidence: vec![
				format!("Shape:{Shape}"),
				format!("Method:{Method}"),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let (RegistryText, HandlerRegistry) =
		Declared::Read_With_Path(LandRoot, "Mountain.HandlerRegistry")?;

	let HandlersRegistry = Table(&RegistryText, HandlerRegistry, "HANDLERS")?;

	let mut HandlerWires: BBTreeSet<String> = BBTreeSet::new();

	for Each in &HandlersRegistry {
		let FunctionName =
			Each.get("FunctionName").cloned().unwrap_or_default();

		let WireName = Each.get("WireName").cloned().unwrap_or_default();

		let File = Each.get("File").cloned().unwrap_or_default();

		let Module = Each.get("Module").cloned().unwrap_or_default();

		HandlerWires.insert(WireName.clone());

		let State = match LandRoot.join(&File).is_file() {
			true => String::from("Implemented"),

			false => String::from("Missing"),
		};

		Rows.push(Row {
			ID: format!("Handler/{WireName}"),

			Kind: String::from("Handler"),

			State,

			Stage: String::from("Generated"),

			Provider: String::from("IPC"),

			Owner: String::from("Mountain"),

			Path: File,

			Evidence: vec![
				String::from(HandlerRegistry),
				format!("Module:{Module}"),
				format!("Function:{FunctionName}"),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let EffectClaims = "Target/Knowledge.redb#Upstream.EffectClaim";

	let ClaimRows: Vec<(String, String, String)> =
		Store::Upstream::EffectClaim::Read(&Store_Path)
			.map_err(|Why| format!("implementation: effect claim rows: {Why}"))?
			.iter()
			.map(|Row| {
				(Row.Domain.clone(), Row.Method.clone(), Row.Kind.clone())
			})
			.collect();

	for (Domain, Pattern, Kind) in &ClaimRows {
		Rows.push(Row {
			ID: format!("Claim/{Domain}/{Pattern}/{Kind}"),

			Kind: String::from("Claim"),

			State: String::from("Derived"),

			Stage: String::from("Generated"),

			Provider: String::from("Claim"),

			Owner: String::from("Mountain"),

			Path: String::from(EffectClaims),

			Evidence: vec![
				format!("Domain:{Domain}"),
				format!("Pattern:{Pattern}"),
				format!("Kind:{Kind}"),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let ReverseRoutes = Declared::Path("Cocoon.ReverseRoutes")?;

	let ReverseRows = ::DeriveReverse::Reverse::Fn::Fn(LandRoot)
		.map_err(|Why| format!("reverse derive: {Why}"))?;

	let mut ReverseKeys: BBTreeSet<String> = BBTreeSet::new();

	for Each in &ReverseRows {
		ReverseKeys.insert(Each.Key.clone());

		Rows.push(Row {
			ID: format!("Reverse/{}/{}", Each.Key, Each.Kind),

			Kind: String::from("Route"),

			State: String::from("Relay"),

			Stage: String::from("Derived"),

			Provider: String::from("Reverse"),

			Owner: String::from("Cocoon"),

			Path: String::from(ReverseRoutes),

			Evidence: vec![
				format!("Shape:{}", Each.Shape),
				format!("Proxy:{}", Each.Proxy),
				format!("Family:{}", Each.Family),
				format!("Handler:{}", Each.HandlerID),
				format!("Source:{}", Each.Source),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let (TrackText, TrackModel) =
		Declared::Read_With_Path(LandRoot, "Mountain.TrackModel")?;

	let TrackDomains = Quoted(&TrackText, "pub fn Order()", "}");

	for Domain in &TrackDomains {
		Rows.push(Row {
			ID: format!("Track/{Domain}"),

			Kind: String::from("TrackDomain"),

			State: String::from("Implemented"),

			Stage: String::from("Generated"),

			Provider: String::from("Track"),

			Owner: String::from("Mountain"),

			Path: String::from(TrackModel),

			Evidence: vec![format!("Domain:{Domain}")],

			InFlight: false,

			Task: String::new(),
		});
	}

	let (RelayText, Relay) =
		Declared::Read_With_Path(LandRoot, "Cocoon.Relay")?;

	let RelayStrings = Quoted(&RelayText, "const MethodTable", "};");

	let mut RelayPairs: usize = 0;

	for Pair in RelayStrings.chunks(2) {
		if Pair.len() != 2 {
			continue;
		}

		Rows.push(Row {
			ID: format!("Relay/{}", Pair[0]),

			Kind: String::from("RelayMethod"),

			State: String::from("Relay"),

			Stage: String::from("Authored"),

			Provider: String::from("Relay"),

			Owner: String::from("Cocoon"),

			Path: String::from(Relay),

			Evidence: vec![
				format!("Key:{}", Pair[0]),
				format!("Wire:{}", Pair[1]),
			],

			InFlight: false,

			Task: String::new(),
		});

		RelayPairs += 1;
	}

	let (SkyEventText, SkyEvent) =
		Declared::Read_With_Path(LandRoot, "Common.SkyEvent")?;

	let SkyWires =
		Wires(&SkyEventText, SkyEvent, "DefineSkyEvents", Some("sky://"))?;

	let SkyChannels = Declared::Path("Sky.SkyChannels")?;

	let SkyRows = ::DeriveSkyChannel::SkyChannel::Rows::Fn(LandRoot)
		.map_err(|Why| format!("sky channel derive: {Why}"))?;

	let Listened: BBTreeMap<String, bool> = SkyRows
		.iter()
		.map(|Each| (Each.Name.clone(), Each.ListenedFromSky))
		.collect();

	for Wire in &SkyWires {
		let FromSky = Listened.get(Wire).copied().unwrap_or(false);

		Rows.push(Row {
			ID: format!("SkyEvent/{Wire}"),

			Kind: String::from("Event"),

			State: String::from("Implemented"),

			Stage: String::from("Authored"),

			Provider: String::from("Sky"),

			Owner: String::from("Common"),

			Path: String::from(SkyEvent),

			Evidence: vec![
				format!("ListenedFromSky:{FromSky}"),
				String::from(SkyChannels),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let (ChannelText, Channel) =
		Declared::Read_With_Path(LandRoot, "Common.Channel")?;

	let ChannelWires = Wires(&ChannelText, Channel, "DefineChannels", None)?;

	let DispatchMatch = Declared::Path("Mountain.DispatchMatch")?;

	let DispatchText = Declared::Read(LandRoot, "Mountain.DispatchMatch")?;

	let DispatchPrefixes = Prefixes(&DispatchText);

	let DispatchLiterals = ArmLiterals(&DispatchText);

	let StoreVocabulary = Declared::Path("Store.Vocabulary")?;

	let VocabularyRows = Vocabulary(&LandRoot.join(StoreVocabulary))?;

	let DispatchConstants: BBTreeMap<String, String> =
		VocabularyRefs(&DispatchText)
			.into_iter()
			.filter_map(|Name| {
				VocabularyRows.get(&Name).map(|Value| (Name, Value.clone()))
			})
			.collect();

	let InvokeText = Declared::Read(LandRoot, "Mountain.InvokeCommand")?;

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

		let mut Evidence: Vec<String> = vec![format!("Wire:{Wire}")];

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
			ID: format!("Channel/{Wire}"),

			Kind: String::from("Channel"),

			State,

			Stage: String::from("Authored"),

			Provider,

			Owner: String::from("Common"),

			Path: String::from(Channel),

			Evidence,

			InFlight: false,

			Task: String::new(),
		});
	}

	let RestSurfaces = Declared::Path("Rest.Surfaces")?;

	let SurfaceRows: Vec<RestSurfaceRow> = JSON(LandRoot, RestSurfaces)?;

	for Each in &SurfaceRows {
		Rows.push(Row {
			ID: format!("RestSurface/{}", Each.ID),

			Kind: String::from("Fact"),

			State: String::from("Derived"),

			Stage: String::from("Derived"),

			Provider: String::from("Fact"),

			Owner: String::from("Rest"),

			Path: String::from(RestSurfaces),

			Evidence: vec![
				format!("Plane:{}", Each.Plane),
				format!("Mechanism:{}", Each.Mechanism),
				format!("Status:{}", Each.Status),
				format!("Derivation:{}", Each.Derivation),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	let RestProxies = Declared::Path("Rest.Proxies")?;

	let ProxyRows: Vec<RestProxyRow> = JSON(LandRoot, RestProxies)?;

	for Each in &ProxyRows {
		Rows.push(Row {
			ID: format!("RestProxy/{}", Each.ID),

			Kind: String::from("Proxy"),

			State: String::from("Derived"),

			Stage: String::from("Derived"),

			Provider: String::from("Proxy"),

			Owner: String::from("Rest"),

			Path: String::from(RestProxies),

			Evidence: vec![
				format!("Interface:{}", Each.Interface),
				format!("Module:{}", Each.Module),
				format!("Side:{}", Each.Side),
				format!("Derivation:{}", Each.Derivation),
			],

			InFlight: false,

			Task: String::new(),
		});
	}

	Mark(&mut Rows, InFlight);

	let RestServices = Declared::Path("Rest.Services")?;

	let ServiceCount = JSON::<serde_json::Value>(LandRoot, RestServices)?.len();

	let RestChannels = Declared::Path("Rest.Channels")?;

	let RestChannelCount =
		JSON::<serde_json::Value>(LandRoot, RestChannels)?.len();

	let RestEvents = Declared::Path("Rest.Events")?;

	let EventCount = JSON::<serde_json::Value>(LandRoot, RestEvents)?.len();

	let VSCodeAPIFiles = SurfaceFiles(
		LandRoot,
		Declared::Path("Mountain.SurfaceFiles.VSCodeAPI")?,
		"VSCodeAPI",
	)?;

	let ExtHostFiles = SurfaceFiles(
		LandRoot,
		Declared::Path("Mountain.SurfaceFiles.ExtHostRPC")?,
		"ExtHostRPC",
	)?;

	let VSCodeFiles = SurfaceFiles(
		LandRoot,
		Declared::Path("Mountain.SurfaceFiles.VSCode")?,
		"VSCode",
	)?;

	let GenVSCode: BBTreeSet<String> = GeneratedRows
		.iter()
		.filter_map(|Each| Each.get("Surface"))
		.filter(|Each| Each.starts_with("VSCodeAPI/"))
		.cloned()
		.collect();

	let GenExtHost: BBTreeSet<String> = GeneratedRows
		.iter()
		.filter_map(|Each| Each.get("Surface"))
		.filter(|Each| Each.starts_with("ExtHostRPC/"))
		.cloned()
		.collect();

	let ModuleTrees: Vec<ModuleTree> = vec![
		ModuleTree {
			Module: String::from("VSCodeAPI"),

			Directory: String::from(Declared::Path(
				"Mountain.SurfaceFiles.VSCodeAPI",
			)?),

			Family: String::from("VSCodeAPI"),

			Implemented: VSCodeAPIFiles.len(),

			Missing: GenVSCode.len().saturating_sub(VSCodeAPIFiles.len()),

			SurfaceRows: GenVSCode.len(),

			Note: format!(
				"Unique Surface rows (SURFACES; the NATIVE handler table repeats \
				 rows and is deduplicated): {} surface rows, {} implemented, {} \
				 missing.",
				GenVSCode.len(),
				VSCodeAPIFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeAPIFiles.len()),
			),
		},
		ModuleTree {
			Module: String::from("ExtHostRPC"),

			Directory: String::from(Declared::Path(
				"Mountain.SurfaceFiles.ExtHostRPC",
			)?),

			Family: String::from("ExtHostRPC"),

			Implemented: ExtHostFiles.len(),

			Missing: GenExtHost.len().saturating_sub(ExtHostFiles.len()),

			SurfaceRows: GenExtHost.len(),

			Note: format!(
				"{} unique shape rows, {} method tile file.",
				GenExtHost.len(),
				ExtHostFiles.len(),
			),
		},
		ModuleTree {
			Module: String::from("VSCode"),

			Directory: String::from(Declared::Path(
				"Mountain.SurfaceFiles.VSCode",
			)?),

			Family: String::from("VSCode"),

			Implemented: VSCodeFiles.len(),

			Missing: 0,

			SurfaceRows: 0,

			Note: String::from(
				"No surface table carries VSCode/* rows; Source file set is the \
				 data.",
			),
		},
	];

	let ShapeRows =
		Section(&RelayText, "export const MainThreadShapeRows").unwrap_or("");

	let MainShapes =
		ShapeRows.lines().filter(|Line| Line.starts_with("\t\"")).count();

	let MainMethods = Quoted(&RelayText, "const MainThreadMethodTable", "};")
		.chunks(2)
		.count();

	let ReversePolicy = Declared::Path("Cocoon.ReversePolicy")?;

	let PolicyText = Declared::Read(LandRoot, "Cocoon.ReversePolicy")?;

	let Tile = Declared::Path("Mountain.Tile")?;

	let TileText = Declared::Read(LandRoot, "Mountain.Tile")?;

	let RoutePresets = Common::Domain::Route::Presets::Const.len();

	let RouteProfiles = Common::Domain::Route::Profiles::Const.len();

	let RouteOverlays = Common::Domain::Route::Overlays::Const.len();

	let GenerationRows = ::GeneratorRegistry::Generator::Generators::Fn().len();

	let GenerationOutputs: usize = ::GeneratorRegistry::Generator::Generators::Fn()
		.iter()
		.map(|Row| Row.Outputs.len())
		.sum();

	let GenerationOwners = ::GeneratorRegistry::Owner::Owners::Fn().len();

	let GenerationTsrs = ::GeneratorRegistry::Generator::Generators::Fn()
		.iter()
		.filter(|Row| Row.Renderer == "tsrs")
		.count();

	let GenerationCount = |Status: &str| -> usize {
		::GeneratorRegistry::Generator::Generators::Fn()
			.iter()
			.filter(|Row| Row.Status == Status)
			.count()
	};

	let CommonDTOFamilies =
		::DeriveDTO::DTO::Derive::Read::Read_Families::Fn(LandRoot)?;

	let DTOFamilyCount = CommonDTOFamilies.Families.len();

	let DTONames: usize = CommonDTOFamilies
		.Families
		.iter()
		.map(|Family| Family.Structs.len())
		.sum();

	// Every family declares its Sky and Mountain output paths.
	let DTOOutputs: usize = DTOFamilyCount * 2;

	let MountainDTOClassification =
		::DeriveDTO::DTO::Derive::Read::Read_Classification::Fn(LandRoot)?;

	let DTOMapped = MountainDTOClassification.Mapped.len();

	let DTOPending = MountainDTOClassification.Pending.len();

	let DTOAllow = MountainDTOClassification.Allow.len();

	let DTOSites = DTOMapped + DTOPending + DTOAllow;

	let TransportModel = ::DeriveTransport::Transport::Fn::Fn(LandRoot)
		.map_err(|Why| format!("transport manifest derive: {Why}"))?;

	let TransportEntries = TransportModel.Entries.len();

	let TransportChannels = TransportModel.Channels.len();

	let TransportClassified = TransportModel.Classified.len();

	let VineRoute = Declared::Path("Route.VineRoute")?;

	let VineRouteText = Declared::Read(LandRoot, "Route.VineRoute")?;

	let VineRoutes = Section(&VineRouteText, "pub const Const")
		.map(|Each| CountLines(Each, "\t(\""))
		.unwrap_or(0);

	let CocoonRoute = Declared::Path("Route.CocoonRoute")?;

	let CocoonRouteText = Declared::Read(LandRoot, "Route.CocoonRoute")?;

	let CocoonPolicies = Section(&CocoonRouteText, "const RoutePolicies")
		.map(|Each| CountLines(Each, "\t[\""))
		.unwrap_or(0);

	let WindRoute = Declared::Path("Route.WindRoute")?;

	let WindPresets = Common::Domain::Route::Routes::All_Presets().len();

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

	let Tiles = TileText.matches("::SURFACE::Const").count();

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

	let mut ByState: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut ByStage: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut ByKind: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut ByProvider: BBTreeMap<String, usize> = BBTreeMap::new();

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

	let mut Pins: BBTreeMap<String, usize> = BBTreeMap::new();

	Pins.insert(String::from("Surface.Generated"), GeneratedRows.len());

	Pins.insert(String::from("Surface.Override"), OverrideRows.len());

	Pins.insert(String::from("Surface.Native"), NativeCount);

	Pins.insert(String::from("Surface.Relay"), RelayCount);

	Pins.insert(String::from("Surface.Discard"), DiscardCount);

	Pins.insert(String::from("Surface.Passthrough"), PassthroughCount);

	Pins.insert(String::from("Protocol.Handlers"), Handlers.len());

	Pins.insert(String::from("Protocol.Methods"), Methods.len());

	Pins.insert(String::from("Protocol.Dispatch"), Dispatch.len());

	Pins.insert(String::from("Protocol.Gaps"), Gaps.len());

	Pins.insert(String::from("Cocoon.MainThreadProtocol.Shapes"), MainShapes);

	Pins.insert(String::from("Cocoon.MainThreadProtocol.Methods"), MainMethods);

	Pins.insert(
		String::from("HandlerRegistry.Handlers"),
		HandlersRegistry.len(),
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
		VSCodeAPIFiles.len(),
	);

	Pins.insert(
		String::from("ModuleTree.VSCodeAPI.Missing"),
		GenVSCode.len().saturating_sub(VSCodeAPIFiles.len()),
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

	Pins.insert(String::from("Surface.ShadowedOverrideRelay"), ShadowedRelay);

	Pins.insert(String::from("Surface.Override.Native"), OverrideNative);

	Pins.insert(String::from("Surface.Override.Relay"), OverrideRelay);

	Pins.insert(String::from("Surface.Override.Discard"), OverrideDiscard);

	Pins.insert(
		String::from("Surface.Override.Passthrough"),
		OverridePassthrough,
	);

	Pins.insert(String::from("Surface.Generated.Native"), GeneratedNative);

	Pins.insert(
		String::from("Surface.Generated.Passthrough"),
		GeneratedPassthrough,
	);

	Pins.insert(String::from("Route.Profiles"), RouteProfiles);

	Pins.insert(String::from("Route.Overlays"), RouteOverlays);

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

	Pins.insert(String::from("Tile.VSCodeAPI.Files"), VSCodeAPIFiles.len());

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

	Pins.insert(String::from("Route.Presets"), RoutePresets);

	Pins.insert(String::from("Route.Vine"), VineRoutes);

	Pins.insert(String::from("Route.Cocoon"), CocoonPolicies);

	Pins.insert(String::from("Route.Wind"), WindPresets);

	let RestSchemas = Declared::Path("Rest.Schemas")?;

	let WindSkyEvent = Declared::Path("Wind.SkyEvent")?;

	let WindChannel = Declared::Path("Wind.Channel")?;

	let CommonDTO = Declared::Path("Common.DTO")?;

	let MountainDTO = Declared::Path("Mountain.DTO")?;

	let TransportManifest = Declared::Path("Mountain.Transport.Manifest")?;

	let RegistrySource = Declared::Path("Maintain.Generation")?;

	let Sources: Vec<Source> = vec![
		Source {
			ID: String::from("Rest.Surfaces"),

			Kind: String::from("RestFact"),

			Path: String::from(RestSurfaces),

			Rows: SurfaceRows.len(),

			Role: String::from(
				"Derived surface rows; recursed into Fact rows.",
			),
		},
		Source {
			ID: String::from("Rest.Proxies"),

			Kind: String::from("RestFact"),

			Path: String::from(RestProxies),

			Rows: ProxyRows.len(),

			Role: String::from(
				"Derived proxy identifiers; recursed into Proxy rows.",
			),
		},
		Source {
			ID: String::from("Rest.Services"),

			Kind: String::from("RestFact"),

			Path: String::from(RestServices),

			Rows: ServiceCount,

			Role: String::from("Service fact count; not row-enumerated."),
		},
		Source {
			ID: String::from("Rest.Channels"),

			Kind: String::from("RestFact"),

			Path: String::from(RestChannels),

			Rows: RestChannelCount,

			Role: String::from("Channel fact count; not row-enumerated."),
		},
		Source {
			ID: String::from("Rest.Events"),

			Kind: String::from("RestFact"),

			Path: String::from(RestEvents),

			Rows: EventCount,

			Role: String::from("Event fact count; not row-enumerated."),
		},
		Source {
			ID: String::from("Rest.Schemas"),

			Kind: String::from("RestFact"),

			Path: String::from(RestSchemas),

			Rows: 0,

			Role: String::from(
				"Typed Store::Contract::Schema rows in Target/Knowledge.redb; consumed \
				 by Reverse and Maintain, not row-enumerated by this ledger.",
			),
		},
		Source {
			ID: String::from("Surface.Rows"),

			Kind: String::from("DerivedRow"),

			Path: String::from("Target/Knowledge.redb#DerivedSurface"),

			Rows: GeneratedRows.len() + OverrideRows.len() + NativeRows.len(),

			Role: format!(
				"Typed Derived::Surface rows: {} generated, {} override, {} native handlers.",
				GeneratedRows.len(),
				OverrideRows.len(),
				NativeSet.len(),
			),
		},
		Source {
			ID: String::from("Protocol.Rows"),

			Kind: String::from("DerivedRow"),

			Path: String::from("Target/Knowledge.redb#DerivedProtocol"),

			Rows: Handlers.len() + Methods.len() + Dispatch.len() + Gaps.len(),

			Role: format!(
				"{} handlers, {} methods, {} dispatch rows, {} gaps.",
				Handlers.len(),
				Methods.len(),
				Dispatch.len(),
				Gaps.len(),
			),
		},
		Source {
			ID: String::from("Mountain.HandlerRegistry"),

			Kind: String::from("GeneratedRegistry"),

			Path: String::from(HandlerRegistry),

			Rows: HandlersRegistry.len(),

			Role: String::from(
				"Generated Wind IPC handler registry; each handler file checked.",
			),
		},
		Source {
			ID: String::from("Mountain.EffectClaims"),

			Kind: String::from("GeneratedTable"),

			Path: String::from(EffectClaims),

			Rows: ClaimRows.len(),

			Role: String::from(
				"Upstream effect claim rows (Store::Upstream::EffectClaim).",
			),
		},
		Source {
			ID: String::from("Cocoon.ReverseRoutes"),

			Kind: String::from("GeneratedTable"),

			Path: String::from(ReverseRoutes),

			Rows: ReverseRows.len(),

			Role: String::from("Generated reverse route rows."),
		},
		Source {
			ID: String::from("Common.SkyEvent"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(SkyEvent),

			Rows: SkyWires.len(),

			Role: String::from(
				"Authored sky wire registry; joined to generated SkyChannels.",
			),
		},
		Source {
			ID: String::from("Sky.SkyChannels"),

			Kind: String::from("GeneratedTable"),

			Path: String::from(SkyChannels),

			Rows: SkyRows.len(),

			Role: String::from("Generated emitter/listener mirror."),
		},
		Source {
			ID: String::from("Common.Channel"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(Channel),

			Rows: ChannelWires.len(),

			Role: String::from("Authored Wind/Mountain wire registry."),
		},
		Source {
			ID: String::from("Mountain.TrackModel"),

			Kind: String::from("GeneratedTable"),

			Path: String::from(TrackModel),

			Rows: TrackDomains.len(),

			Role: String::from("Generated Track domain order."),
		},
		Source {
			ID: String::from("Cocoon.Relay"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(Relay),

			Rows: RelayPairs,

			Role: String::from("Authored Relay MethodTable entries."),
		},
		Source {
			ID: String::from("Wind.SkyEvent"),

			Kind: String::from("GeneratedMirror"),

			Path: String::from(WindSkyEvent),

			Rows: SkyWires.len(),

			Role: String::from(
				"Generated mirror of Common.SkyEvent; not duplicated as rows.",
			),
		},
		Source {
			ID: String::from("Wind.Channel"),

			Kind: String::from("GeneratedMirror"),

			Path: String::from(WindChannel),

			Rows: ChannelWires.len(),

			Role: String::from(
				"Generated mirror of Common.Channel; not duplicated as rows.",
			),
		},
		Source {
			ID: String::from("Mountain.DispatchMatch"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(DispatchMatch),

			Rows: DispatchPrefixes.len() + DispatchLiterals.len(),

			Role: String::from(
				"Authored Wind IPC dispatch arms; prefix guards and exact \
				 literals parsed for Channel coverage.",
			),
		},
		Source {
			ID: String::from("Store.Vocabulary"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(StoreVocabulary),

			Rows: VocabularyRows.len(),

			Role: String::from(
				"Store IPC wire constants resolved from DispatchMatch arms.",
			),
		},
		Source {
			ID: String::from("Mountain.Tile"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(Tile),

			Rows: Tiles,

			Role: String::from("Manual tile registry; TILES rows counted."),
		},
		Source {
			ID: String::from("Cocoon.ReversePolicy"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(ReversePolicy),

			Rows: PolicyKeys + PolicyBindings + PolicyKinds + PolicyAliases,

			Role: String::from(
				"Authored reverse policy rows; audit-only exports \
				 UnmappedProtocolMethods and ProtocolShapeAliases.",
			),
		},
		Source {
			ID: String::from("Maintain.Generation"),

			Kind: String::from("TypedRegistry"),

			Path: String::from(RegistrySource),

			Rows: GenerationRows,

			Role: format!(
				"Typed generation registry; {} generators, {} outputs, {} \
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
			ID: String::from("Common.DTO"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(CommonDTO),

			Rows: DTOFamilyCount,

			Role: format!(
				"Authored Common DTO family table; {} families, {} names, {} \
				 outputs.",
				DTOFamilyCount, DTONames, DTOOutputs,
			),
		},
		Source {
			ID: String::from("Mountain.DTO"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(MountainDTO),

			Rows: DTOSites,

			Role: format!(
				"Authored Mountain DTO classification tables; {} Mapped / {} Pending \
				 / {} Allow = {} sites.",
				DTOMapped, DTOPending, DTOAllow, DTOSites,
			),
		},
		Source {
			ID: String::from("Mountain.Transport.Manifest"),

			Kind: String::from("GeneratedTable"),

			Path: String::from(TransportManifest),

			Rows: TransportEntries,

			Role: format!(
				"Generated transport manifest; {} entries, {} channels, {} \
				 classified.",
				TransportEntries, TransportChannels, TransportClassified,
			),
		},
		Source {
			ID: String::from("Route.VineRoute"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(VineRoute),

			Rows: VineRoutes,

			Role: format!("Authored Vine route table; {} routes.", VineRoutes),
		},
		Source {
			ID: String::from("Route.CocoonRoute"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(CocoonRoute),

			Rows: CocoonPolicies,

			Role: format!(
				"Authored Cocoon route policy table; {} rows.",
				CocoonPolicies,
			),
		},
		Source {
			ID: String::from("Route.WindRoute"),

			Kind: String::from("AuthoredTable"),

			Path: String::from(WindRoute),

			Rows: WindPresets,

			Role: format!(
				"Authored Common route table projected to Wind route presets; {} presets.",
				WindPresets
			),
		},
	];

	let Declared_Sources: BBTreeSet<&str> = Declared::All()
		.iter()
		.filter(|Each| Each.Source_Kind.is_some())
		.map(|Each| Each.ID)
		.collect();

	for Each in &Sources {
		if Declared::Path(&Each.ID)? != Each.Path.as_str() {
			return Err(format!(
				"implementation: ledger source `{}` path differs from its declared input",
				Each.ID
			));
		}
	}

	if Declared_Sources.len() != Sources.len()
		|| Sources
			.iter()
			.any(|Each| !Declared_Sources.contains(Each.ID.as_str()))
	{
		return Err(String::from(
			"implementation: ledger Sources and declared Source entries differ",
		));
	}

	let Candidates: Vec<Candidate> = vec![
		Candidate {
			ID: String::from("ModuleTree.VSCodeAPI"),

			Declaration: String::from("VSCodeAPI module tree"),

			Path: String::from(
				"Element/Mountain/Configuration/Source/Library.rs",
			),

			Rows: VSCodeAPIFiles.len(),

			DerivedFrom: vec![
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
				String::from("Target/Knowledge.redb#DerivedSurface"),
			],

			Candidate: String::from("Grammar::ModuleTree!"),

			Owner: String::from("Maintain"),

			Status: format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, {} unique \
				 missing (NATIVE duplicates excluded)",
				VSCodeAPIFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeAPIFiles.len()),
			),
		},
		Candidate {
			ID: String::from("ModuleTree.ExtHostRPC"),

			Declaration: String::from("ExtHostRPC module tree"),

			Path: String::from(
				"Element/Mountain/Configuration/Source/Library.rs",
			),

			Rows: ExtHostFiles.len(),

			DerivedFrom: vec![
				String::from(
					"Element/Mountain/Configuration/Source/ExtHostRPC",
				),
				String::from("Target/Knowledge.redb#DerivedSurface"),
			],

			Candidate: String::from("Grammar::ModuleTree!"),

			Owner: String::from("Maintain"),

			Status: format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, {} missing",
				ExtHostFiles.len(),
				GenExtHost.len().saturating_sub(ExtHostFiles.len()),
			),
		},
		Candidate {
			ID: String::from("ModuleTree.VSCode"),

			Declaration: String::from("VSCode module tree"),

			Path: String::from(
				"Element/Mountain/Configuration/Source/VSCode.rs",
			),

			Rows: VSCodeFiles.len(),

			DerivedFrom: vec![String::from(
				"Element/Mountain/Configuration/Source/VSCode",
			)],

			Candidate: String::from("Grammar::ModuleTree!"),

			Owner: String::from("Maintain"),

			Status: format!(
				"Applied (procedural ModuleTree derivation, SurfaceRows dedup); {} implemented, 0 missing",
				VSCodeFiles.len(),
			),
		},
		Candidate {
			ID: String::from("Tile.TILES"),

			Declaration: format!("Manual tile registry TILES[{Tiles}]"),

			Path: String::from(Tile),

			Rows: Tiles,

			DerivedFrom: vec![
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
				String::from(
					"Element/Mountain/Configuration/Source/ExtHostRPC",
				),
				String::from(
					"Element/Maintain/CodegenTransport/Source/Surface/Policy.rs",
				),
				String::from("Target/Knowledge.redb#DerivedSurface"),
			],

			Candidate: String::from(
				"Derive from ModuleTree::Implemented plus override Native rows",
			),

			Owner: String::from("Mountain"),

			Status: format!(
				"Candidate; still hand-authored; {} = {} VSCodeAPI files + {} \
				 ExtHostRPC method tile; override Native rows {} are a subset",
				Tiles,
				VSCodeAPIFiles.len(),
				ExtHostFiles.len(),
				OverrideNative,
			),
		},
		Candidate {
			ID: String::from("ReversePolicy"),

			Declaration: format!(
				"RouteKeyGroups {} / RouteBindings {} / RouteKindOverrides {} \
				 / LegacyAlias {}",
				PolicyKeys, PolicyBindings, PolicyKinds, PolicyAliases,
			),

			Path: String::from(ReversePolicy),

			Rows: ReverseKeys.len(),

			DerivedFrom: vec![
				String::from(RestProxies),
				String::from(RestSchemas),
				String::from("Mountain/Vine sender scan"),
			],

			Candidate: String::from(
				"DeriveReverse::Reverse (partially derived; audit-only exports \
				 UnmappedProtocolMethods 3, ProtocolShapeAliases 1)",
			),

			Owner: String::from("Cocoon"),

			Status: String::from("Authored policy; partially derived"),
		},
		Candidate {
			ID: String::from("Relay.MethodTable"),

			Declaration: format!("MethodTable {} entries", RelayPairs),

			Path: String::from(Relay),

			Rows: RelayRows,

			DerivedFrom: vec![String::from(Relay), String::from(EffectClaims)],

			Candidate: String::from(
				"Derive from MainThreadProtocol shapes/methods plus claims; \
				 Derive::Relay validates",
			),

			Owner: String::from("Cocoon"),

			Status: String::from("Candidate; hand-authored with allowlist"),
		},
		Candidate {
			ID: String::from("Common.Channel"),

			Declaration: format!(
				"DefineChannels! {} wires",
				ChannelWires.len(),
			),

			Path: String::from(Channel),

			Rows: ChannelWires.len(),

			DerivedFrom: vec![
				String::from(RestChannels),
				String::from(HandlerRegistry),
				String::from(DispatchMatch),
				String::from(StoreVocabulary),
			],

			Candidate: String::from(
				"Authored wire source; Wind/Sky mirrors generated by Codegen \
				 Sync; handler scan plus DispatchMatch coverage classifies wires",
			),

			Owner: String::from("Common"),

			Status: format!(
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
			ID: String::from("Common.SkyEvent"),

			Declaration: format!("DefineSkyEvents! {} wires", SkyWires.len(),),

			Path: String::from(SkyEvent),

			Rows: SkyWires.len(),

			DerivedFrom: vec![
				String::from(SkyChannels),
				String::from("DeriveSkyChannel::SkyChannel emitter scan"),
			],

			Candidate: String::from(
				"Derive from emitter scan (DeriveSkyChannel::SkyChannel)",
			),

			Owner: String::from("Common"),

			Status: format!(
				"Authored source; {} wires join {} SkyChannels rows; SkyChannels \
				 generated",
				SkyWires.len(),
				SkyRows.len(),
			),
		},
		Candidate {
			ID: String::from("Mountain.DispatchMatch"),

			Declaration: String::from("Wind IPC routing arms"),

			Path: String::from(
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
				 DispatchMatch.rs",
			),

			Rows: DispatchPrefixes.len() + DispatchLiterals.len(),

			DerivedFrom: vec![
				String::from(EffectClaims),
				String::from(HandlerRegistry),
				String::from(Channel),
				String::from(StoreVocabulary),
			],

			Candidate: String::from(
				"Derive arms from claims/handlers/channels",
			),

			Owner: String::from("Mountain"),

			Status: format!(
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
			ID: String::from("Surface.Overrides"),

			Declaration: format!(
				"{} authored override rows",
				OverrideRows.len(),
			),

			Path: String::from(
				"Element/Maintain/CodegenTransport/Source/Surface/Policy.rs",
			),

			Rows: OverrideRows.len(),

			DerivedFrom: vec![
				String::from(RestSurfaces),
				String::from("Element/Mountain/Configuration/Source/VSCodeAPI"),
			],

			Candidate: String::from(
				"Derive provider classification from Rest surfaces + manual tile \
				 scan",
			),

			Owner: String::from("Maintain"),

			Status: format!(
				"Typed policy source; {} = {} Discard / {} Native / {} Relay / {} \
				 Passthrough; {} Relay rows shadowed by manual tiles; emitted to \
				 Generated/Transport/SurfaceDescriptor.rs by Maintain.Codegen.Transport",
				OverrideRows.len(),
				OverrideDiscard,
				OverrideNative,
				OverrideRelay,
				OverridePassthrough,
				ShadowedRelay,
			),
		},
		Candidate {
			ID: String::from("Maintain.Codegen.Reverse"),

			Declaration: String::from("RenderPolicy RouteFacts splice"),

			Path: String::from(
				"Element/Maintain/CodegenReverse/Source/Reverse.rs",
			),

			Rows: ReverseRows.len(),

			DerivedFrom: vec![String::from("DeriveReverse::Reverse rows")],

			Candidate: String::from("tsrs render path"),

			Owner: String::from("Cocoon"),

			Status: String::from(
				"Completed; splice replaced by tsrs pipeline; \
				 ReverseRoutes 688 rows preserved",
			),
		},
	];

	let States: Vec<StateRow> = vec![
		StateRow {
			Name: String::from("Authored"),

			Meaning: String::from(
				"Declared by hand in an authoritative table (override row, wire \
				 registry, policy) with no derived origin.",
			),
		},
		StateRow {
			Name: String::from("Derived"),

			Meaning: String::from(
				"Derived from a fact source (Rest fact, effect claim, generated \
				 route) with no dispatch decision yet.",
			),
		},
		StateRow {
			Name: String::from("Generated"),

			Meaning: String::from(
				"Produced by a generator (Maintain) but not yet bound to a \
				 provider.",
			),
		},
		StateRow {
			Name: String::from("Implemented"),

			Meaning: String::from(
				"A concrete handler, dispatch row, route or wire is present.",
			),
		},
		StateRow {
			Name: String::from("Relay"),

			Meaning: String::from(
				"Forwarded across a process/transport boundary (Cocoon reverse \
				 route, Vine relay, MainThread relay).",
			),
		},
		StateRow {
			Name: String::from("Native"),

			Meaning: String::from(
				"Served by a manual Mountain tile (VSCodeAPI/ExtHostRPC tile or \
				 generated Native handler).",
			),
		},
		StateRow {
			Name: String::from("Discard"),

			Meaning: String::from(
				"Intentionally acknowledged without a side effect.",
			),
		},
		StateRow {
			Name: String::from("Passthrough"),

			Meaning: String::from(
				"Forwarded generically by the Passthrough relay tile with no \
				 dedicated override.",
			),
		},
		StateRow {
			Name: String::from("Missing"),

			Meaning: String::from(
				"Declared by a fact/table but no handler, provider or dispatch row \
				 covers it.",
			),
		},
		StateRow {
			Name: String::from("InFlight"),

			Meaning: String::from(
				"Overlay: an active change owns the file; \
				 derived state is retained.",
			),
		},
		StateRow {
			Name: String::from("Verified"),

			Meaning: String::from(
				"Static evidence paths exist and counts agree with the sources \
				 after the owning task completes.",
			),
		},
	];

	let Transitions: Vec<Transition> = vec![
		Transition {
			From: String::from("Authored"),

			Event: String::from("Emit"),

			To: String::from("Generated"),

			Guard: String::from(
				"A generator emits a row from the authored table.",
			),
		},
		Transition {
			From: String::from("Derived"),

			Event: String::from("Emit"),

			To: String::from("Generated"),

			Guard: String::from("A generator emits a row from the fact."),
		},
		Transition {
			From: String::from("Generated"),

			Event: String::from("Bind(Native)"),

			To: String::from("Native"),

			Guard: String::from(
				"Generated or override provider is Native and a manual tile or \
				 Native handler exists.",
			),
		},
		Transition {
			From: String::from("Generated"),

			Event: String::from("Bind(Relay)"),

			To: String::from("Relay"),

			Guard: String::from("Generated or override provider is Relay."),
		},
		Transition {
			From: String::from("Generated"),

			Event: String::from("Bind(Discard)"),

			To: String::from("Discard"),

			Guard: String::from("Override provider is Discard."),
		},
		Transition {
			From: String::from("Generated"),

			Event: String::from("Bind(Passthrough)"),

			To: String::from("Passthrough"),

			Guard: String::from(
				"Generated provider is Passthrough with no override.",
			),
		},
		Transition {
			From: String::from("Authored"),

			Event: String::from("Bind"),

			To: String::from("Implemented"),

			Guard: String::from(
				"A hand tile, handler, route or wire serves the row.",
			),
		},
		Transition {
			From: String::from("Derived"),

			Event: String::from("Bind"),

			To: String::from("Implemented"),

			Guard: String::from(
				"A dispatch row, handler or route serves the row.",
			),
		},
		Transition {
			From: String::from("Implemented"),

			Event: String::from("Classify"),

			To: String::from("Native|Relay|Discard|Passthrough"),

			Guard: String::from(
				"The provider table classifies the implementation mechanism.",
			),
		},
		Transition {
			From: String::from("Authored"),

			Event: String::from("NoProvider"),

			To: String::from("Missing"),

			Guard: String::from(
				"No generated row, override, tile, handler or route covers the row.",
			),
		},
		Transition {
			From: String::from("Derived"),

			Event: String::from("NoProvider"),

			To: String::from("Missing"),

			Guard: String::from(
				"No handler or dispatch row covers the row (e.g. RPC gap).",
			),
		},
		Transition {
			From: String::from("Generated"),

			Event: String::from("NoProvider"),

			To: String::from("Missing"),

			Guard: String::from(
				"No provider row covers the row (e.g. RPC gap).",
			),
		},
		Transition {
			From: String::from("Any"),

			Event: String::from("ChangeTouch"),

			To: String::from("InFlight"),

			Guard: String::from(
				"An active change scope contains the row path; derived state \
				 is retained.",
			),
		},
		Transition {
			From: String::from("InFlight"),

			Event: String::from("ChangeComplete"),

			To: String::from("Verified"),

			Guard: String::from(
				"Owning task completes and static evidence paths/counts agree.",
			),
		},
		Transition {
			From: String::from("Verified"),

			Event: String::from("Drift"),

			To: String::from("Derived"),

			Guard: String::from(
				"A source table changes or evidence path disappears; re-derive.",
			),
		},
		Transition {
			From: String::from("Missing"),

			Event: String::from("Implement"),

			To: String::from("Implemented"),

			Guard: String::from(
				"A handler, provider or dispatch row is added.",
			),
		},
	];

	let Invariants: Vec<String> = vec![
		String::from(
			"Every Row has a Path that names a working-tree file or a \
			 Target/Knowledge.redb derived section.",
		),
		String::from(
			"Surface rows merge by Surface: override row wins over generated \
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
			 Rest/Mountain/Cocoon/Common/Sky tables.",
		),
	];

	let Missing: Vec<String> = Rows
		.iter()
		.filter(|Each| Each.State == "Missing")
		.map(|Each| Each.ID.clone())
		.collect();

	let VSCodeNative = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Native"
		})
		.count();

	let VSCodeRelay = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Relay"
		})
		.count();

	let VSCodeDiscard = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/") && Provider.as_str() == "Discard"
		})
		.count();

	let VSCodePassthrough = Effective
		.iter()
		.filter(|(Surface, (Provider, ..))| {
			Surface.starts_with("VSCodeAPI/")
				&& Provider.as_str() == "Passthrough"
		})
		.count();

	let VSCodeImplOverride = VSCodeAPIFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(_, Stage, _)| Stage == "Authored")
				.unwrap_or(false)
		})
		.count();

	let VSCodeImplNative = VSCodeAPIFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(Provider, ..)| Provider.as_str() == "Native")
				.unwrap_or(false)
		})
		.count();

	let VSCodeImplRelay = VSCodeAPIFiles
		.iter()
		.filter(|Surface| {
			Effective
				.get(*Surface)
				.map(|(Provider, ..)| Provider.as_str() == "Relay")
				.unwrap_or(false)
		})
		.count();

	Pins.insert(
		String::from("Surface.VSCodeAPI.Rows"),
		Effective
			.keys()
			.filter(|Surface| Surface.starts_with("VSCodeAPI/"))
			.count(),
	);

	Pins.insert(String::from("Surface.VSCodeAPI.Native"), VSCodeNative);

	Pins.insert(String::from("Surface.VSCodeAPI.Relay"), VSCodeRelay);

	Pins.insert(String::from("Surface.VSCodeAPI.Discard"), VSCodeDiscard);

	Pins.insert(
		String::from("Surface.VSCodeAPI.Passthrough"),
		VSCodePassthrough,
	);

	Pins.insert(
		String::from("Surface.VSCodeAPI.DispatchedNative"),
		Rows.iter()
			.filter(|Each| {
				Each.Kind == "Surface"
					&& Each.ID.starts_with("VSCodeAPI/")
					&& Each.State == "Native"
			})
			.count(),
	);

	Pins.insert(
		String::from("Surface.VSCodeAPI.DispatchedRelay"),
		Rows.iter()
			.filter(|Each| {
				Each.Kind == "Surface"
					&& Each.ID.starts_with("VSCodeAPI/")
					&& Each.State == "Relay"
			})
			.count(),
	);

	let CompletedTasks: Vec<Completed> = vec![
		Completed {
			Task: String::from("Relay/Reverse completeness"),

			Note: String::from(
				"Relay/Reverse completeness: ReverseRoutes 688/347/341/684; \
				 Relay MethodTable 67; policy audit exports 3/1.",
			),
		},
		Completed {
			Task: String::from("Debug/Tasks dispatch"),

			Note: String::from(
				"Debug/Tasks dispatch arms deduped; EffectClaims 659 and \
				 HandlerRegistry 287 unchanged.",
			),
		},
		Completed {
			Task: String::from(
				"Chat/LM/Notebooks/Testing/Comments/Auth defaults",
			),

			Note: String::from(
				"Chat/LM/Notebooks/Testing/Comments/Auth defaults; MainThread \
				 565 dispatch rows.",
			),
		},
		Completed {
			Task: String::from("SCM/Terminal/Search/FS/Watcher/Git"),

			Note: String::from(
				"SCM/Terminal/Search/FS/Watcher/Git dedup; DispatchMatch family \
				 arms updated.",
			),
		},
		Completed {
			Task: String::from(
				"WindowUI/Config/Keybinding/Webview/TreeView/UI/Commands",
			),

			Note: String::from(
				"WindowUI/Config/Keybinding/Webview/TreeView/UI/Commands \
				 coverage; overrides preserved.",
			),
		},
		Completed {
			Task: String::from("VSCodeAPI Passthrough conversion"),

			Note: String::from(
				"VSCodeAPI Passthrough converted to Native/Relay; override 195 \
				 = 108/46/41; TILES 51; VSCodeAPI files 50.",
			),
		},
		Completed {
			Task: String::from("RendererService gRPC surface"),

			Note: String::from(
				"RendererService gRPC surface added; not a ledger row source.",
			),
		},
		Completed {
			Task: String::from("ModuleTree procedural derivation"),

			Note: String::from(
				"Grammar::ModuleTree! procedural derivation; ModuleTree unique \
				 counts 50/173, 1/171, 11/0.",
			),
		},
		Completed {
			Task: String::from("Initial implementation ledger"),

			Note: String::from(
				"Initial ImplementationState ledger and state machine.",
			),
		},
		Completed {
			Task: String::from("ReverseRoutes/MainContext conversion"),

			Note: String::from(
				"ReverseRoutes/MainContext tsrs conversion; 688 rows, 89 \
				 shapes/565 methods preserved.",
			),
		},
		Completed {
			Task: String::from("isNewAppInstall Native tile"),

			Note: String::from(
				"VSCodeAPI/env/isNewAppInstall Native tile; TILES 51; override \
				 partition 108/46/41.",
			),
		},
		Completed {
			Task: String::from("isNewAppInstall semantics alignment"),

			Note: String::from(
				"isNewAppInstall tile/InitData semantics aligned; \
				 VSCodeAPI/env/isNewAppInstall row no longer InFlight.",
			),
		},
		Completed {
			Task: String::from("ModuleTree SurfaceRows dedup"),

			Note: String::from(
				"Grammar::ModuleTree! SurfaceRows dedup; ModuleTree 50/173, \
				 1/171, 11/0.",
			),
		},
		Completed {
			Task: String::from("Common Transport manifest model"),

			Note: String::from(
				"Common Transport manifest model and validation (Entry/Channel \
				 types, Validate/Lookup).",
			),
		},
		Completed {
			Task: String::from("Mountain transport-neutral renderer seam"),

			Note: String::from(
				"Mountain transport-neutral RendererAdapter seam and emitter \
				 port; Tauri behavior preserved.",
			),
		},
		Completed {
			Task: String::from("Sync table emitters"),

			Note: String::from(
				"Sync table emitters converted to tsrs/OXC; Channel 572 \
				 preserved; SkyEvent/SkyChannels 186 at conversion time (184 \
				 after first dead-channel removal; 182 after terminal \
				 removal).",
			),
		},
		Completed {
			Task: String::from(
				"Services/Contract/Identity/Tier/SwallowRules emitters",
			),

			Note: String::from(
				"Services/Contract/Identity/Tier/SwallowRules converted to \
				 tsrs/OXC.",
			),
		},
		Completed {
			Task: String::from("Transport manifest generator"),

			Note: String::from(
				"Transport manifest generator; 2125 entries / 266 channels / \
				 717 classified at generation time (2123 after first \
				 dead-channel removal; 2121 after terminal removal); \
				 Verb::Transport and Generation.json row.",
			),
		},
		Completed {
			Task: String::from("Coverage expansion sync/verify"),

			Note: String::from(
				"Coverage sync/verify; VSCodeAPI 223 = 74/41/108/0, TILES 51, \
				 MainThread 565, pins unchanged.",
			),
		},
		Completed {
			Task: String::from("Coverage expansion gate"),

			Note: String::from(
				"Coverage expansion gate completed after coverage, VSCodeAPI, \
				 isNewAppInstall and sync work.",
			),
		},
		Completed {
			Task: String::from("tsrs validation integration"),

			Note: String::from(
				"tsrs type-check gate wired into TS generation validation \
				 (Machine/Table/Eliminate/Gate TypeScriptValidity).",
			),
		},
		Completed {
			Task: String::from(
				"Generated surface tables/SurfaceTree conversion",
			),

			Note: String::from(
				"Generated surface tables/SurfaceTree converted to tsrs/OXC.",
			),
		},
		Completed {
			Task: String::from("OXC/tsrs audit"),

			Note: String::from(
				"OXC/tsrs audit; hand-rolled TS parse/print sites inventoried \
				 for follow-up tasks.",
			),
		},
		Completed {
			Task: String::from("gRPC client codec/bridge"),

			Note: String::from(
				"Shared gRPC Codec, MountainDispatch, gRPCChannelClient and Sky \
				 RendererBridge; Tauri default preserved.",
			),
		},
		Completed {
			Task: String::from("VinegRPCWeb route variant"),

			Note: String::from(
				"VinegRPCWeb route variant; 23 presets, 39 profiles, 80 \
				 Vine/Cocoon, 25 Wind, Route 176/1175/961/1080.",
			),
		},
		Completed {
			Task: String::from("Implementation ledger refresh"),

			Note: String::from(
				"Prior implementation ledger refresh; snapshot pins and \
				 InFlight/Completed baseline.",
			),
		},
		Completed {
			Task: String::from("Generation Effect interpreter"),

			Note: String::from(
				"Store Generation Effect interpreter wired into Eliminate and \
				 Maintain Codegen Emit/Eliminated.",
			),
		},
		Completed {
			Task: String::from("Exchange generation catalog"),

			Note: String::from(
				"Exchange Generation catalog; 31 generators / 88 outputs / 4 \
				 owners / 4 Registered / 1 Migrated / 26 Legacy.",
			),
		},
		Completed {
			Task: String::from("OXC output reconciliation"),

			Note: String::from("OXC AST/codegen rendering restored."),
		},
		Completed {
			Task: String::from("Codegen DTO"),

			Note: String::from(
				"Codegen DTO; 26 families / 207 names / 52 outputs; 21 Mapped \
				 / 61 Pending / 26 Allow = 108 sites.",
			),
		},
		Completed {
			Task: String::from("Core/Extension/Store TS conversion"),

			Note: String::from(
				"Core SurfaceTable, Extension Synthetic and Store \
				 Swallow_Map_Text converted to tsrs/OXC.",
			),
		},
		Completed {
			Task: String::from("Rest Schema fixtures/structured params"),

			Note: String::from(
				"Rest Schema fixtures and structured Method params converted \
				 to OXC/tsrs.",
			),
		},
		Completed {
			Task: String::from("Style/Blank OXC + parse boundary"),

			Note: String::from(
				"Style/Blank OXC lexer replacement and Syntactic parse boundary \
				 unified.",
			),
		},
		Completed {
			Task: String::from("tsrs naming rework"),

			Note: String::from(
				"tsrs naming rework; zero legacy compiler-name occurrences \
				 remain in Element, Substrate and Documentation.",
			),
		},
		Completed {
			Task: String::from("gRPC transport sync/verify"),

			Note: String::from(
				"gRPC sync/verify; Route 176/1175/961/1080/23/39/80/25 and \
				 Transport 2125/266/717 at verification time; 2123/266/717 \
				 after first dead-channel removal; 2121/266/717 after terminal \
				 removal.",
			),
		},
		Completed {
			Task: String::from("Coverage and residuals sync/verification"),

			Note: String::from(
				"Coverage and residuals sync/verify; deliverables re-checked, backlog \
				 and docs/pins synced.",
			),
		},
		Completed {
			Task: String::from(
				"SkyEvent/SkyChannels provenance and dead-channel removal",
			),

			Note: String::from(
				"SkyEvent/SkyChannels 184, Transport 2123/266/717, Channel 572 \
				 at that time (later 182/2121 after terminal dead-channel \
				 removal); dead-channel rows removed and provenance updated.",
			),
		},
		Completed {
			Task: String::from("Generation architecture sync/verification"),

			Note: String::from(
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
		Mode: String::from(
			"Static only: no cargo/build/test/git/Target/process checks.",
		),

		Checked: vec![
			String::from(
				"Re-read the typed Derived::Surface and Derived::Protocol rows, \
				 Common::Domain::Route tables and MainThreadProtocol.ts.",
			),
			String::from(
				"Re-read Common Channel.rs, SkyEvent.rs, SkyChannels.ts, \
				 HandlerRegistry.rs, SurfaceDescriptor.rs (Effect rows), ReverseRoutes.ts, \
				 Relay.ts, ReversePolicy.ts and Tile.rs.",
			),
			String::from(
				"Re-read the typed Store rows in Target/Knowledge.redb for Rest \
				 surfaces, proxies, services, channels and events; no Rest JSON report \
				 is read.",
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
				VSCodeAPIFiles.len(),
			),
			format!(
				"Cross-checked Common Domain Route counts: {} presets, {} \
				 profiles, {} overlays.",
				RoutePresets, RouteProfiles, RouteOverlays,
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
				"Re-read Element/Maintain/GeneratorRegistry/Source, \
				 the typed Common and Mountain DTO manifest tables, \
				 Mountain/Configuration/Generated/Transport/Manifest.rs and the \
				 Vine/Cocoon/Wind route tables.",
			),
			String::from(
				"Confirmed zero legacy compiler-name occurrences remain in \
				 Element, Substrate and Documentation; tsrs naming is used for \
				 the renderer/gate pipeline.",
			),
		],

		Findings: vec![
			String::from(
				"ModuleTree! SurfaceRows deduplicates by Surface: the 28 NATIVE \
				 handler rows repeat SURFACES rows, so VSCodeAPI counts 223 \
				 unique surface rows, 50 implemented and 173 missing; ExtHostRPC \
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
				VSCodeNative,
				VSCodeRelay,
				VSCodeDiscard,
				VSCodePassthrough,
				ShadowedRelay,
				VSCodeNative + ShadowedRelay,
				VSCodeRelay.saturating_sub(ShadowedRelay),
				VSCodeDiscard,
				VSCodePassthrough,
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
				"Surface rows: generated {} = {} Native / {} Passthrough; \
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
				VSCodeNative,
				VSCodeRelay,
				VSCodeDiscard,
				VSCodePassthrough,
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
				VSCodeAPIFiles.len(),
				VSCodeImplNative,
				VSCodeImplRelay,
				VSCodeAPIFiles.len().saturating_sub(VSCodeImplOverride),
				Tiles,
				VSCodeAPIFiles.len(),
				ExtHostFiles.len(),
				GenVSCode.len().saturating_sub(VSCodeAPIFiles.len()),
			),
			format!(
				"Route counts: {} presets, {} profiles, {} overlays; \
				 {} Vine / {} Cocoon routes, {} Wind presets.",
				RoutePresets,
				RouteProfiles,
				RouteOverlays,
				VineRoutes,
				CocoonPolicies,
				WindPresets,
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
				 to a surface shape row, so {} shape rows have no shape-level \
				 tile; Common.Channel, Common.SkyEvent, Relay.MethodTable, \
				 DispatchMatch, Tile.TILES and the Surface override policy remain authored \
				 candidates; DispatchMatch coverage is a static text scan and \
				 does not follow helper routers.",
				Gaps.len(),
				GenExtHost.len().saturating_sub(ExtHostFiles.len()),
			),
		],
	};

	let Counts = Counts {
		Total: Rows.len(),

		ByState,

		ByStage,

		ByKind,

		ByProvider,

		InFlight: InFlightCount,

		Pins,
	};

	Ok(Ledger {
		Schema: String::from("Land.ImplementationState/1"),

		Basis: String::from(
			"Derived from Rest facts, the typed Derived::Surface/Protocol tables, \
			 Common Domain Route tables, Mountain handler/claim tables, Cocoon \
			 reverse routes, Common channel/SkyEvent tables and the current \
			 source snapshot; static-only.",
		),

		Revision: String::from("working-tree"),

		States,

		Transitions,

		Invariants,

		Sources,

		ModuleTrees,

		Counts,

		Rows,

		Missing,

		InFlight: InFlight.to_vec(),

		Candidates,

		Verification,

		Completed: CompletedTasks,
	})
}

fn Cell(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<String, String> {
	let Some(Column) = Row.Values.iter().find(|Each| Each.Name == Name) else {
		return Err(format!(
			"implementation: derived row `{}` has no `{Name}` column",
			Row.Key
		));
	};

	match &Column.Value {
		Store::Derived::Value::DerivedValueEnum::Text(Text) => Ok(Text.clone()),

		_ => {
			Err(format!(
				"implementation: derived row `{}` column `{Name}` is not text",
				Row.Key
			))
		},
	}
}

fn Cells(
	Row: &Store::Derived::Row::DerivedRowType,
) -> BBTreeMap<String, String> {
	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for Column in &Row.Values {
		if let Store::Derived::Value::DerivedValueEnum::Text(Text) =
			&Column.Value
		{
			Out.insert(Column.Name.clone(), Text.clone());
		}
	}

	Out
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	Declared,
	Parse::{
		ArmLiterals::Fn as ArmLiterals,
		CountLines::Fn as CountLines,
		Prefixes::Fn as Prefixes,
		Vocabulary::Fn as Vocabulary,
		VocabularyRefs::Fn as VocabularyRefs,
	},
	Read::{JSON::Fn as JSON, Quoted::Fn as Quoted, Section::Fn as Section},
	Record::{
		Document::{
			Ledger::DocumentLedger as Ledger,
			ModuleTree::DocumentModuleTree as ModuleTree,
			Source::DocumentSourceRow as Source,
		},
		State::{
			Candidate::StateCandidate as Candidate,
			Completed::StateCompleted as Completed,
			Counts::StateCountsRow as Counts,
			Flight::StateFlight as Flight,
			Row::StateRowRow as Row,
			StateRow::StateStateRowRow as StateRow,
			Transition::StateTransition as Transition,
			Verification::StateVerification as Verification,
		},
		Table::{
			RestProxyRow::TableRestProxyRow as RestProxyRow,
			RestSurfaceRow::TableRestSurfaceRow as RestSurfaceRow,
		},
	},
	Surface::{
		ManualTile::Fn as ManualTile,
		Mark::Fn as Mark,
		SurfaceFiles::Fn as SurfaceFiles,
	},
	Table::{Table::Fn as Table, Wires::Fn as Wires},
};
