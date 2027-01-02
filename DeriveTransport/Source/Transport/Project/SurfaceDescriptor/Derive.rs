//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Derive: derive one canonical SurfaceDescriptor row per typed VS Code surface member
//!
//! ## Contract
//!
//! - `Fn(Model, LandRoot) -> Result<Vec<Common::Notice::SurfaceDescriptor>,
//!   String>`: derives one canonical `Common::Notice::SurfaceDescriptor`
//!   (`Container<SurfaceKind>` / `Row<SurfaceKind>`: `NoticeID` + `Body:
//!   Surface::Descriptor::Struct`) row per typed VS Code surface member from
//!   the upstream facts and typed owners; the parent module's contract lists
//!   the source families, policy rows and refusal rules.
//! - `MUST` derive only from upstream facts and existing typed owners; no
//!   hand-maintained descriptor table exists (mechanism: reads
//!   `Store::Upstream`, the `Store::Derived::IdentifierVocabulary` context-key
//!   rows and Common tables).
//! - Refuses an unclassified route, a missing or stale command-dispatch row and
//!   every row-validation fault with `Err`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::SurfaceDescriptor`; the
//!   parent module owns the shared contract.

/// Derive one SurfaceDescriptor row per typed VS Code surface member.
pub fn Fn(
	Model: &super::super::Model::ProjectModelRow,

	LandRoot: &Path,
) -> Result<Vec<Common::Notice::SurfaceDescriptor>, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut Rows: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	let Wire_Owners = Parse::WireOwnerMap::Fn(LandRoot);

	let mut Covered_Wires: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	let Provenance =
		match Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path) {
			Ok(Manifest)
				if !Manifest.Upstream.Version.is_empty()
					|| !Manifest.Upstream.Digest.is_empty() =>
			{
				format!(
					"Maintain.Codegen.Transport@SurfaceDescriptor/1 upstream={}@{}",
					Manifest.Upstream.Version, Manifest.Upstream.Digest
				)
			},

			_ => String::from("Maintain.Codegen.Transport@SurfaceDescriptor/1"),
		};

	// --- Transport manifest entries: HostBoundaryIPC / WorkbenchService /
	// Effect / ExternalProtocol / MainThreadProtocol members ---
	for EntryRow in &Model.Entries {
		if !["IPC/", "Handler/", "SkyEvent/", "Reverse/", "Protocol/Dispatch/"]
			.iter()
			.any(|Prefix| EntryRow.NoticeID.starts_with(Prefix))
		{
			return Err(format!(
				"surface-descriptor: unclassified route `{}`: no origin family (expected IPC/, Handler/, SkyEvent/, Reverse/ or Protocol/Dispatch/)",
				EntryRow.NoticeID
			));
		}

		let (KindValue, PatternValue) =
			Classify::EntryKind::Fn(&EntryRow.NoticeID, EntryRow.Body.Kind);

		let (Shape, Member) = match EntryRow.NoticeID.starts_with("SkyEvent/") {
			true => {
				(String::from("SkyEvent"), EntryRow.Body.Handler.Wire.clone())
			},

			false => Identifier::SplitID::Fn(&EntryRow.NoticeID),
		};

		let mut Row = Row::Base::Fn(
			KindValue,
			PatternValue,
			&Shape,
			&Member,
			&Provenance,
		);

		Row.TypeSignature = match EntryRow.NoticeID.starts_with("SkyEvent/") {
			true => format!("SkyEvent<{}>", EntryRow.Body.Handler.Wire),

			false => {
				format!(
					"{}.{}({}) -> {}",
					Shape,
					Member,
					EntryRow.Body.Handler.Wire,
					Classify::ReplyClass::Fn(EntryRow.Body.Kind)
				)
			},
		};

		Row.Handle = EntryRow
			.Body
			.Proxy
			.as_ref()
			.map(|Each| Each.ID.clone())
			.unwrap_or_else(|| String::from("None"));

		Row.Key = EntryRow
			.Body
			.Proxy
			.as_ref()
			.map(|Each| Each.Interface.clone())
			.unwrap_or_else(|| String::from("string"));

		Row.Direction = match EntryRow.Body.Direction {
			Common::Transport::Manifest::Entry::Direction::ClientToHost => {
				"ClientToHost"
			},

			Common::Transport::Manifest::Entry::Direction::HostToClient => {
				"HostToClient"
			},

			Common::Transport::Manifest::Entry::Direction::Bidirectional => {
				"Bidirectional"
			},
		}
		.to_string();

		Row.Request = EntryRow.Body.Shape.Name.clone();

		Row.Response = Classify::ReplyClass::Fn(EntryRow.Body.Kind).to_string();

		Row.Event = match EntryRow.Body.Kind {
			Common::Transport::Manifest::Entry::Kind::Event
			| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
				"Event".to_string()
			},

			_ => "None".to_string(),
		};

		Row.Codec = Classify::CodecOfWire::Fn(EntryRow.Body.Wire).to_string();

		Row.Owner = EntryRow.Body.Owner.AsStr().to_string();

		Row.ReplyPolicy = match EntryRow.Body.Kind {
			Common::Transport::Manifest::Entry::Kind::Request
			| Common::Transport::Manifest::Entry::Kind::ChannelCall => {
				"Reply".to_string()
			},

			_ => "NoReply".to_string(),
		};

		Row.EffectPolicy = match EntryRow.Body.EffectClaim.is_some() {
			true => "EffectClaims".to_string(),

			false => "None".to_string(),
		};

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = Classify::CapabilityOfKind::Fn(KindValue).to_string();

		Row.Tier = Classify::TierOfKind::Fn(KindValue).to_string();

		// Capability attribution from the single IPC route-tier owner
		// (`Common::IPC::Channel::Route::Tier`) and the canonical FeatureCore
		// capability row. Applies to IPC wires and handler entries (including
		// bare camelCase handler wires such as `treeView`); owner, guard, tier
		// default and implementation policy are derived from
		// FeatureCore::Service.
		let mut Capability_Attributed = false;

		if let Some(Capability) =
			Classify::TierCapabilityOf::Fn(EntryRow.Body.Wire.AsStr())
		{
			if let Some(Cap) =
				::FeatureCore::Registry::Capability::Find::Fn(Capability)
			{
				Capability_Attributed = true;

				Row.Capability = Capability.to_string();

				Row.Tier = Service::Tier_Default(Cap.Name, Cap.Default);

				Row.Guard = format!(
					"OwnerGate:{};Tier:{}",
					Service::Host_Of(Cap.Default, Cap.Strategy),
					Cap.TierGate.Key()
				);
			}
		}

		Row.Family = match EntryRow.NoticeID.starts_with("IPC/") {
			true => "IPC",

			false => Identifier::ShapePrefix::Fn(&EntryRow.NoticeID),
		}
		.to_string();

		Row.Source = "Transport::Manifest::Entry".to_string();

		Row.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = match KindValue {
			Kind::Enum::MainThreadProtocol => {
				State::Implementation::Enum::Stock
			},

			Kind::Enum::Effect => State::Implementation::Enum::Stock,

			_ => State::Implementation::Enum::Bridge,
		};

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1;

		// Handler entries (WorkbenchService rows) whose wire maps to a
		// Rust-host capability carry the derived Rust owner, native
		// implementation and Implemented state after the generic defaults.
		if Capability_Attributed && KindValue == Kind::Enum::WorkbenchService {
			if let Some(Capability) =
				Classify::TierCapabilityOf::Fn(EntryRow.Body.Wire.AsStr())
			{
				if let Some(Cap) =
					::FeatureCore::Registry::Capability::Find::Fn(Capability)
				{
					if Service::Host_Of(Cap.Default, Cap.Strategy)
						== Service::Host_Rust
					{
						Row.Owner = Service::Owner_Of(
							Cap.Domain,
							Cap.Default,
							Cap.Strategy,
						)
						.to_string();

						Row.Implementation = Service::Implementation_Of(
							Cap.Default,
							Cap.Strategy,
						);

						Row.State = State::Lifecycle::Enum::Implemented;
					}
				}
			}
		}

		if EntryRow.NoticeID.starts_with("IPC/") {
			Covered_Wires.insert(EntryRow.Body.Handler.Wire.clone());

			if let Some((Class, Detail)) =
				Wire_Owners.get(EntryRow.Body.Handler.Wire.as_str())
			{
				match Class.as_str() {
					"MountainHandler" | "MountainPrefixArm" => {
						Row.Owner = String::from("Mountain");

						if !Capability_Attributed {
							Row.Guard = String::from("OwnerGate");

							Row.Tier = String::from("Mountain");
						}

						Row.Implementation =
							State::Implementation::Enum::Native;

						Row.State = State::Lifecycle::Enum::Implemented;

						Row.Tests = format!("wire-owner:{}", Detail);
					},

					"NodeTier" => {
						Row.Owner = String::from("Node");

						Row.Guard = String::from("Tier");

						Row.Tier = String::from("Node");

						if !Capability_Attributed {
							Row.Capability = Detail.clone();
						}

						Row.Implementation =
							State::Implementation::Enum::Bridge;

						Row.State = State::Lifecycle::Enum::Owned;

						Row.Tests = format!("wire-owner:{}", Detail);
					},

					"CocoonBridge" => {
						Row.Owner = String::from("Node");

						Row.Guard = String::from("OwnerGate");

						Row.Tier = String::from("Node");

						Row.Implementation =
							State::Implementation::Enum::Bridge;

						Row.State = State::Lifecycle::Enum::Owned;

						Row.Tests = format!("wire-owner:{}", Detail);
					},

					"Disabled" => {
						Row.Owner = String::from("None");

						Row.Guard = String::from("OwnerGate");

						Row.Tier = String::from("Mountain");

						Row.Implementation =
							State::Implementation::Enum::Disabled;

						Row.State = State::Lifecycle::Enum::Owned;

						Row.Verification = State::Verification::Enum::None;

						Row.EffectPolicy = "Disabled".to_string();

						Row.Tests = format!("wire-owner:{}", Detail);
					},

					"Unimplemented" => {
						Row.Owner = String::from("None");

						Row.Implementation =
							State::Implementation::Enum::Missing;

						Row.State = State::Lifecycle::Enum::Described;
					},

					_ => {},
				}
			}
		}

		Rows.push(Row);
	}

	// --- Upstream nativeHost methods absent from the Common channel registry:
	// HostBoundaryIPC rows owned by the Mountain NativeHost::Router ---
	for (Wire, Method, Class, Detail) in
		Parse::NativeHostMethodMap::Fn(LandRoot)
	{
		if Covered_Wires.contains(&Wire) {
			continue;
		}

		let mut Row = Row::Base::Fn(
			Kind::Enum::HostBoundaryIPC,
			Pattern::Enum::RequestResponse,
			"NativeHost",
			&Method,
			&Provenance,
		);

		Row.TypeSignature = format!("NativeHost.{Method}({Wire}) -> Value");

		Row.Direction = "ClientToHost".to_string();

		Row.Request = "Value".to_string();

		Row.Response = "Reply".to_string();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = "TierNativeHost".to_string();

		Row.Tier = "Mountain".to_string();

		Row.Family = "IPC".to_string();

		Row.Source =
			"Rest::Contract::Schema(ICommonNativeHostService) + NativeHost::Router"
				.to_string();

		Row.Tests = format!("wire-owner:{Detail}");

		if Class == "MountainHandler" {
			Row.Owner = "Mountain".to_string();

			Row.State = State::Lifecycle::Enum::Implemented;

			Row.Implementation = State::Implementation::Enum::Native;
		} else {
			Row.Owner = "None".to_string();

			Row.State = State::Lifecycle::Enum::Described;

			Row.Implementation = State::Implementation::Enum::Missing;
		}

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1;

		Rows.push(Row);
	}

	// --- Transport channels: stream units ---
	for Channel in &Model.Channels {
		let ID = Channel.NoticeID.as_str();

		let KindValue = match ID.starts_with("IPC/") {
			true => Kind::Enum::HostBoundaryIPC,

			false => {
				match ID.starts_with("ExtHostRPC/") {
					true => Kind::Enum::MainThreadProtocol,

					false => Kind::Enum::ExternalProtocol,
				}
			},
		};

		let mut Row = Row::Base::Fn(
			KindValue,
			Pattern::Enum::Stream,
			"Channel",
			ID,
			&Provenance,
		);

		Row.TypeSignature = format!("Channel<{ID}>");

		Row.Direction = "Bidirectional".to_string();

		Row.Event = "ChannelEvent".to_string();

		Row.Codec = Classify::CodecOfWire::Fn(Channel.Body.Wire).to_string();

		Row.Owner = Classify::TierOfKind::Fn(KindValue).to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = Classify::CapabilityOfKind::Fn(KindValue).to_string();

		Row.Tier = Classify::TierOfKind::Fn(KindValue).to_string();

		Row.Family = "Channel".to_string();

		Row.Source = "Transport::Manifest::Channel".to_string();

		Row.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = State::Implementation::Enum::Bridge;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1;

		Rows.push(Row);
	}

	// --- Derived MainThreadProtocol rows: one per protocol method/event ---
	let Protocol_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
	)
	.map_err(|Why| {
		format!("surface-descriptor: MainThreadProtocol rows: {Why}")
	})?;

	for Row in &Protocol_Rows {
		let Shape = Cell::TextValue::Fn(Row, "Shape");

		let Method = match Cell::Text::Fn(Row, "Method") {
			true => Cell::TextValue::Fn(Row, "Method"),

			false => Row.Key.clone(),
		};

		if Shape.is_empty() || Method.is_empty() {
			continue;
		}

		let Event = Cell::Flag::Fn(Row, "Event");

		let PatternValue = match Event {
			true => Pattern::Enum::Event,

			false => Pattern::Enum::RequestResponse,
		};

		let mut Out = Row::Base::Fn(
			Kind::Enum::MainThreadProtocol,
			PatternValue,
			&Shape,
			&Method,
			"Maintain.Codegen.MainThreadProtocol",
		);

		let Request = Cell::TextValue::Fn(Row, "Request");

		let Response = Cell::TextValue::Fn(Row, "Response");

		Out.TypeSignature =
			format!("{Shape}.{Method}({Request}) -> {Response}");

		Out.Direction = "Bidirectional".to_string();

		Out.Request = Request;

		Out.Response = Response;

		Out.Event = match Event {
			true => "Event".to_string(),

			false => "None".to_string(),
		};

		Out.Codec = match Cell::List::Fn(Row, "TypeNames").is_empty() {
			true => "Hosted::Boundary".to_string(),

			false => "Contract::CrossLanguage".to_string(),
		};

		Out.Owner = match Cell::Text::Fn(Row, "Owner") {
			true => Cell::TextValue::Fn(Row, "Owner"),

			false => "StockRenderer".to_string(),
		};

		Out.ReplyPolicy = match Cell::Flag::Fn(Row, "RequiresReplyRouting") {
			true => "RefuseNoRenderer".to_string(),

			false => "NoReply".to_string(),
		};

		Out.EffectPolicy = match Cell::Text::Fn(Row, "SideEffect") {
			true => Cell::TextValue::Fn(Row, "SideEffect"),

			false => "None".to_string(),
		};

		Out.Guard = match Cell::Text::Fn(Row, "Guard") {
			true => Cell::TextValue::Fn(Row, "Guard"),

			false => "OwnerGate".to_string(),
		};

		Out.SessionScope = "Session".to_string();

		Out.Capability = "TierMainThread".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "MainThreadProtocol".to_string();

		Out.Source = "Store::Derived::MainThreadProtocol".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 2;

		Rows.push(Out);
	}

	// --- EffectClaims rows: one Effect contract per upstream claim ---
	let Claim_Rows =
		Store::Upstream::EffectClaim::Read(&Store_Path).map_err(|Why| {
			format!("surface-descriptor: EffectClaim rows: {Why}")
		})?;

	let mut Claims: Vec<(String, String, String)> = Claim_Rows
		.iter()
		.map(|Each| {
			(Each.Domain.clone(), Each.Method.clone(), Each.Kind.clone())
		})
		.collect();

	Claims.sort();

	Claims.dedup();

	for (Domain, Method, ClaimKind) in &Claims {
		let Member = format!("{Method}:{ClaimKind}");

		let mut Out = Row::Base::Fn(
			Kind::Enum::Effect,
			Pattern::Enum::Effect,
			Domain,
			&Member,
			"Maintain.Codegen.Transport@EffectClaims",
		);

		Out.TypeSignature = format!("Effect<{Domain}:{Method}:{ClaimKind}>");

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = "Mountain".to_string();

		Out.ReplyPolicy = "NoReply".to_string();

		Out.EffectPolicy = "EffectClaims".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Session".to_string();

		Out.Capability = "TierEffect".to_string();

		Out.Tier = "Mountain".to_string();

		Out.Family = "EffectClaims".to_string();

		Out.Source = "Store::Upstream::EffectClaim".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Derived Surface rows: workbench/UI surfaces and Native handlers ---
	let Surface_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Surface,
	)
	.map_err(|Why| format!("surface-descriptor: Surface rows: {Why}"))?;

	let mut Generated_Surface: std::collections::BTreeMap<
		String,
		(String, String, String, String),
	> = std::collections::BTreeMap::new();

	let mut Override_Surface: std::collections::BTreeMap<
		String,
		(String, String, String, String, String, String),
	> = std::collections::BTreeMap::new();

	let mut Native_Surface: Vec<(String, String, String, String, String)> =
		Vec::new();

	for Row in &Surface_Rows {
		if Row.Key == "Summary" {
			continue;
		}

		let RowKind = Cell::TextValue::Fn(Row, "RowKind");

		let Surface = match Cell::Text::Fn(Row, "Surface") {
			true => Cell::TextValue::Fn(Row, "Surface"),

			false => Row.Key.clone(),
		};

		let Tile = Cell::TextValue::Fn(Row, "Tile");

		let Match = Cell::TextValue::Fn(Row, "Match");

		let Provider = Cell::TextValue::Fn(Row, "Provider");

		let State = Cell::TextValue::Fn(Row, "State");

		match RowKind.as_str() {
			"Generated" => {
				Generated_Surface
					.insert(Surface, (Tile, Match, Provider, State));
			},

			"Override" => {
				Override_Surface.insert(
					Surface,
					(
						Tile,
						Match,
						Provider,
						State,
						Cell::TextValue::Fn(Row, "Reason"),
						Cell::TextValue::Fn(Row, "Evidence"),
					),
				);
			},

			"Native" => {
				Native_Surface.push((
					Surface,
					Cell::TextValue::Fn(Row, "Kind"),
					Cell::TextValue::Fn(Row, "Args"),
					Cell::TextValue::Fn(Row, "Result"),
					Row.Key.clone(),
				));
			},

			_ => {},
		}
	}

	let Surface_Kind_Of = |Surface: &str| -> Kind::Enum {
		if Surface.starts_with("ExtHostRPC/") {
			Kind::Enum::MainThreadProtocol
		} else if Surface.starts_with("VSCodeAPI/") {
			Kind::Enum::ExtensionAPI
		} else if Surface.starts_with("Node/") {
			Kind::Enum::WorkbenchService
		} else {
			Kind::Enum::UserInterfaceLocalOnly
		}
	};

	let Surface_Pattern_Of = |KindValue: Kind::Enum| -> Pattern::Enum {
		match KindValue {
			Kind::Enum::MainThreadProtocol => Pattern::Enum::RequestResponse,

			Kind::Enum::ExtensionAPI => Pattern::Enum::Callback,

			Kind::Enum::WorkbenchService => Pattern::Enum::Command,

			_ => Pattern::Enum::LocalOnly,
		}
	};

	let mut All_Surfaces: std::collections::BTreeSet<String> =
		Generated_Surface.keys().cloned().collect();

	All_Surfaces.extend(Override_Surface.keys().cloned());

	for Surface in All_Surfaces {
		let (mut Mut_Tile, mut Mut_Match, mut Mut_Provider, mut Mut_State) =
			Generated_Surface.get(&Surface).cloned().unwrap_or_default();

		let mut Mut_Reason = String::new();

		let mut Mut_Evidence = String::new();

		let Is_Override = Override_Surface.contains_key(&Surface);

		if let Some((Tile, Match, Provider, State, Reason, Evidence)) =
			Override_Surface.get(&Surface)
		{
			if !Tile.is_empty() {
				Mut_Tile = Tile.clone();
			}

			if !Match.is_empty() {
				Mut_Match = Match.clone();
			}

			if !Provider.is_empty() {
				Mut_Provider = Provider.clone();
			}

			if !State.is_empty() {
				Mut_State = State.clone();
			}

			Mut_Reason = Reason.clone();

			Mut_Evidence = Evidence.clone();
		}

		let _ = Mut_State;

		let KindValue = Surface_Kind_Of(&Surface);

		let PatternValue = Surface_Pattern_Of(KindValue);

		let Shape = Surface.split('/').next().unwrap_or("Surface").to_string();

		let Member = Surface.clone();

		let mut Out = Row::Base::Fn(
			KindValue,
			PatternValue,
			&Shape,
			&Member,
			"Maintain.Codegen.Transport",
		);

		let ProviderValue = match Mut_Provider.is_empty() {
			true => {
				return Err(format!(
					"surface-descriptor: surface row `{Surface}` has no effective provider"
				));
			},

			false => Mut_Provider,
		};

		let RowStateValue = match Is_Override {
			true => "Override",

			false => "ProductTile",
		};

		Out.TypeSignature = format!(
			"Surface<{Surface}>:provider={ProviderValue};rowState={RowStateValue}"
		);

		if !Mut_Reason.is_empty() {
			Out.TypeSignature.push_str(&format!(";reason={Mut_Reason}"));
		}

		if !Mut_Evidence.is_empty() {
			Out.TypeSignature.push_str(&format!(";evidence={Mut_Evidence}"));
		}

		Out.Direction = match KindValue {
			Kind::Enum::UserInterfaceLocalOnly => "Local",

			_ => "Bidirectional",
		}
		.to_string();

		Out.Codec = match PatternValue {
			Pattern::Enum::LocalOnly => "None".to_string(),

			_ => "Hosted::Boundary".to_string(),
		};

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = match PatternValue {
			Pattern::Enum::LocalOnly => "None".to_string(),

			_ => "Reply".to_string(),
		};

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierWorkbench".to_string();

		Out.Tier = "Stock".to_string();

		if let Some(Capability) =
			Classify::CapabilityOfSurfaceMember::Fn(&Member)
		{
			if let Some(Cap) =
				::FeatureCore::Registry::Capability::Find::Fn(Capability)
			{
				Out.Capability = Capability.to_string();

				Out.Tier = Service::Tier_Default(Cap.Name, Cap.Default);

				Out.Guard = format!(
					"OwnerGate:{};Tier:{}",
					Service::Host_Of(Cap.Default, Cap.Strategy),
					Cap.TierGate.Key()
				);
			}
		}

		Out.Family = "Surface".to_string();

		Out.Source = "Store::Derived::Surface".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Out.Tile = Mut_Tile;

		Out.Match = Mut_Match;

		Out.Provider = ProviderValue.clone();

		Out.RowState = RowStateValue.to_string();

		// Effective-provider classification: a manual-tile Native binding is
		// native glue, a Relay binding relays through the shared owner, a
		// Discard binding is an explicit typed Disabled decision, and every
		// other provider is stock-owned upstream behavior.
		match ProviderValue.as_str() {
			"Native" => {
				Out.Implementation = State::Implementation::Enum::Native;
			},

			"Relay" => {
				Out.Implementation = State::Implementation::Enum::Bridge;
			},

			"Discard" => {
				Out.Implementation = State::Implementation::Enum::Disabled;

				Out.State = State::Lifecycle::Enum::Owned;

				Out.Verification = State::Verification::Enum::None;

				Out.EffectPolicy = "Disabled".to_string();
			},

			_ => {},
		}

		Rows.push(Out);
	}

	let mut Native_Index = 0usize;

	for (Surface, Handler_Kind, Args, Result, Key) in &Native_Surface {
		let Index = Key
			.rsplit('/')
			.next()
			.unwrap_or("")
			.parse::<usize>()
			.unwrap_or(Native_Index);

		Native_Index += 1;

		let KindValue = Surface_Kind_Of(Surface);

		let PatternValue = Surface_Pattern_Of(KindValue);

		let Member = format!("{Surface}#{Index:04}");

		let mut Out = Row::Base::Fn(
			KindValue,
			PatternValue,
			"SurfaceNative",
			&Member,
			"Maintain.Codegen.Transport@Native",
		);

		Out.TypeSignature =
			format!("Native<{Surface}>({Handler_Kind}) -> {Result}");

		Out.Direction = "Bidirectional".to_string();

		Out.Request = Handler_Kind.clone();

		Out.Event = Args.clone();

		Out.Response = Result.clone();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "Reply".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierWorkbench".to_string();

		Out.Tier = "Stock".to_string();

		if let Some(Capability) =
			Classify::CapabilityOfSurfaceMember::Fn(&Member)
		{
			if let Some(Cap) =
				::FeatureCore::Registry::Capability::Find::Fn(Capability)
			{
				Out.Capability = Capability.to_string();

				Out.Tier = Service::Tier_Default(Cap.Name, Cap.Default);

				Out.Guard = format!(
					"OwnerGate:{};Tier:{}",
					Service::Host_Of(Cap.Default, Cap.Strategy),
					Cap.TierGate.Key()
				);
			}
		}

		Out.Family = "SurfaceNative".to_string();

		Out.Source = "Store::Derived::Surface".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Out.Tile = format!("SurfaceNative/{Surface}");

		Out.Match = Handler_Kind.clone();

		Out.Provider = "Native".to_string();

		Out.RowState = "Native".to_string();

		Rows.push(Out);
	}

	// --- Swallow policy rows: one policy descriptor per authored swallow
	// pattern ---
	for &(Swallow_Pattern, Swallow_Kind, Swallow_Owner) in
		Common::IPC::Channel::Route::Swallow
	{
		let mut Out = Row::Base::Fn(
			Kind::Enum::HostBoundaryIPC,
			Pattern::Enum::Command,
			"Swallow",
			Swallow_Pattern,
			"Common::IPC::Channel::Route::Swallow",
		);

		Out.TypeSignature =
			format!("Swallow<{Swallow_Pattern}>:{Swallow_Kind}");

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = Swallow_Owner.to_string();

		Out.ReplyPolicy = "NoReply".to_string();

		let Action = match Swallow_Kind {
			"Discard" => "DISCARD",

			"Native" => "SWALLOW",

			Other => Other,
		};

		Out.EffectPolicy = "SwallowPolicy".to_string();

		Out.Guard = format!("{Action}:{Swallow_Owner}");

		Out.SessionScope = "Stateless".to_string();

		Out.Capability = "TierIPC".to_string();

		Out.Tier = "Mountain".to_string();

		Out.Family = "SwallowPolicy".to_string();

		Out.Source = "Common::IPC::Channel::Route::Swallow".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Authored product-disable policy rows: owned Disabled decisions ---
	for Witness in Common::Disable::Policy::Witness {
		let Subject = match Witness.Subject {
			Common::Disable::Policy::WitnessSubject::Capability(Name)
			| Common::Disable::Policy::WitnessSubject::Contribution(Name) => Name,
		};

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"DisableWitness",
			Witness.Module,
			"Common::Disable::Policy",
		);

		Out.TypeSignature =
			format!("DisableWitness<{Subject}>:{}", Witness.Module);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Rest".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "Disabled".to_string();

		Out.Guard = "DisablePolicy".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = Subject.to_string();

		Out.Tier = "All".to_string();

		Out.Family = "DisablePolicy".to_string();

		Out.Source = "Common::Disable::Policy".to_string();

		Out.Tests = "Element/Rest/Test/Disable".to_string();

		Out.State = State::Lifecycle::Enum::Owned;

		Out.Implementation = State::Implementation::Enum::Disabled;

		Out.Verification = State::Verification::Enum::None;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Suffix in Common::Disable::Policy::Retained {
		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"DisableRetained",
			Suffix,
			"Common::Disable::Policy",
		);

		Out.TypeSignature = format!("DisableRetained<{Suffix}>");

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Rest".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "Retained".to_string();

		Out.Guard = "DisablePolicy".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Tier = "All".to_string();

		Out.Family = "DisablePolicy".to_string();

		Out.Source = "Common::Disable::Policy".to_string();

		Out.Tests = "Element/Rest/Test/Disable".to_string();

		Out.State = State::Lifecycle::Enum::Owned;

		Out.Implementation = State::Implementation::Enum::Disabled;

		Out.Verification = State::Verification::Enum::None;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- ProviderRegistration families ---
	for ProviderRow in Common::Provider::Registration::Rows {
		let mut Out = Row::Base::Fn(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"Provider",
			ProviderRow.Name,
			"Common::Provider::Registration",
		);

		Out.TypeSignature = format!("Provider<{}>", ProviderRow.Name);

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = ProviderRow.Owner.to_string();

		Out.ReplyPolicy = "NoReply".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "Hosted::Registration::Broker".to_string();

		Out.SessionScope = "Session".to_string();

		Out.Capability = "TierProvider".to_string();

		Out.Tier = "Mountain".to_string();

		Out.Family = "ProviderRegistration".to_string();

		Out.Source = "Common::Provider::Registration::Rows".to_string();

		Out.Tests =
			"Element/Common/Configuration/Source/ObjectOwnership/Test.rs"
				.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Bridge;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- LanguageFeatures provider kinds and ExtHost reverse protocols: one
	// Provider/ProviderRegistration row per ProviderType kind and per derived
	// ExtHost proxy, from upstream VS Code facts (protocol shapes, schema
	// methods, d.ts surface and the Common ProviderType variants) ---
	Rows.extend(LanguageFeature::ProviderRows::Fn(&Store_Path, LandRoot)?);

	// --- ObjectOwnership families ---
	for OwnershipRow in Common::ObjectOwnership::Table::Rows {
		let Slug = OwnershipRow.Family.As_Str();

		let mut Out = Row::Base::Fn(
			Kind::Enum::ObjectHandle,
			Pattern::Enum::ObjectHandle,
			"Object",
			Slug,
			"Common::ObjectOwnership",
		);

		Out.TypeSignature = format!("ObjectHandle<{Slug}>");

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = OwnershipRow.Authority.to_string();

		Out.ReplyPolicy = "NoReply".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "Hosted::Object::Registry".to_string();

		Out.SessionScope = "Session".to_string();

		Out.Capability = "TierObject".to_string();

		Out.Tier = "Mountain".to_string();

		Out.Family = "ObjectOwnership".to_string();

		Out.Source = "Common::ObjectOwnership::Table::Rows".to_string();

		Out.Tests =
			"Element/Common/Configuration/Source/ObjectOwnership/Test.rs"
				.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Bridge;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Context keys: State/StateSnapshot rows ---
	let Context_View = Common::Generated::IdentifierVocabulary::View::Fn(&Store_Path)
		.map_err(|Why| format!("surface-descriptor: context-key rows: {Why}"))?;

	let Context_Keys: Vec<&str> = Context_View.Identifiers(
		Common::Generated::IdentifierVocabulary::Vocabulary::ContextKey,
	);

	for Context_Key in Context_Keys.iter().copied() {
		let mut Out = Row::Base::Fn(
			Kind::Enum::State,
			Pattern::Enum::StateSnapshot,
			"ContextKey",
			Context_Key,
			"Maintain.Codegen.Identity@ContextKey",
		);

		Out.TypeSignature = format!("ContextKey<{Context_Key}>");

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierContextKey".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContextKey".to_string();

		Out.Source = "Store::Derived::IdentifierVocabulary::ContextKey".to_string();

		Out.Tests = "Element/Common/Test/Generated/ContextKey.rs".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Upstream contribution families: configuration keys, views, view
	// containers, context keys, API proposals and workbench modules ---
	let Contribution = Store::Upstream::Contribution::Read(&Store_Path)
		.map_err(|Why| {
			format!("surface-descriptor: Contribution rows: {Why}")
		})?;

	let Contribution_Tests = "Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs";

	for Each in &Contribution.ConfigurationKeys {
		let Member = format!("{}@{}@{}", Each.Key, Each.Module, Each.Line);

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"ConfigurationKey",
			&Member,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature =
			format!("ConfigurationKey<{}:{}>", Each.Key, Each.Type);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierConfiguration".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionConfigurationKey".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Each in &Contribution.Views {
		let Member = format!("{}@{}@{}", Each.ID, Each.Module, Each.Line);

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"View",
			&Member,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature = format!("View<{}>", Each.ID);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierView".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionView".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Each in &Contribution.ViewContainers {
		let Member = format!("{}@{}@{}", Each.ID, Each.Module, Each.Line);

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"ViewContainer",
			&Member,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature = format!("ViewContainer<{}>", Each.ID);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierViewContainer".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionViewContainer".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Context in &Contribution.ContextKeys {
		if Context_Keys
			.iter()
			.any(|Each| *Each == Context.ID.as_str())
		{
			continue;
		}

		let mut Out = Row::Base::Fn(
			Kind::Enum::State,
			Pattern::Enum::StateSnapshot,
			"ContextKey",
			&Context.ID,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature = format!("ContextKey<{}>", Context.ID);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierContextKey".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionContextKey".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Each in &Contribution.APIProposals {
		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"APIProposal",
			&Each.ID,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature =
			format!("APIProposal<{}:{}>", Each.ID, Each.Proposal);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierAPIProposal".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionAPIProposal".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	for Each in &Contribution.WorkbenchModules {
		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::LocalOnly,
			"WorkbenchModule",
			&Each.Module,
			"Store::Upstream::Contribution",
		);

		Out.TypeSignature = format!("WorkbenchModule<{}>", Each.Module);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierWorkbench".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "ContributionWorkbenchModule".to_string();

		Out.Source = "Store::Upstream::Contribution".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Menu items: one row per Store::Inventory::Menu append site ---
	let Menu_Rows = Store::Inventory::Menu::Read(&Store_Path)
		.map_err(|Why| format!("surface-descriptor: Menu rows: {Why}"))?;

	for Each in &Menu_Rows {
		let Member = format!(
			"{}@{}@{}@{}",
			Each.Command,
			Each.Group,
			Each.Module,
			Each.Line.unwrap_or(0)
		);

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::Command,
			"Menu",
			&Member,
			"Store::Inventory::Menu",
		);

		Out.TypeSignature = format!("Menu<{}:{}>", Each.Command, Each.Group);

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "Reply".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierMenu".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "Menu".to_string();

		Out.Source = "Store::Inventory::Menu".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Keybinding rules: one row per Store::Inventory::Keybinding rule ---
	let Keybinding_Rows = Store::Inventory::Keybinding::Read(&Store_Path)
		.map_err(|Why| format!("surface-descriptor: Keybinding rows: {Why}"))?;

	for Each in &Keybinding_Rows {
		let Member = format!(
			"{}@{}@{}@{}",
			Each.Command,
			Each.Key,
			Each.Module,
			Each.Line.unwrap_or(0)
		);

		let mut Out = Row::Base::Fn(
			Kind::Enum::Contribution,
			Pattern::Enum::Command,
			"Keybinding",
			&Member,
			"Store::Inventory::Keybinding",
		);

		Out.TypeSignature =
			format!("Keybinding<{}:{}>", Each.Command, Each.Key);

		Out.Direction = "ClientToHost".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "Reply".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierKeybinding".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "Keybinding".to_string();

		Out.Source = "Store::Inventory::Keybinding".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Command dispatch rows: one typed dispatch row per unique command id
	// from the Rest contribution projection
	// (Store::Derived::ContributionRegistry) with dispatch completeness,
	// handler-key binding and freshness validation ---
	Rows.extend(CommandDispatch::Rows(&Store_Path, Contribution_Tests)?);

	// --- vscode.d.ts declared schema rows: normalized TypeShape kind rows ---
	let Type_Rows = Store::Upstream::VSCodeType::Read(&Store_Path)
		.map_err(|Why| format!("surface-descriptor: VSCodeType rows: {Why}"))?;

	for Each in &Type_Rows {
		let mut Out = Row::Base::Fn(
			Kind::Enum::ExtensionAPI,
			Pattern::Enum::LocalOnly,
			"VSCodeType",
			&Each.ID,
			"Store::Upstream::VSCodeType",
		);

		Out.TypeSignature = format!("TypeShape<{}:{}>", Each.Kind, Each.Name);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Node".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierExtensionAPI".to_string();

		Out.Tier = "Node".to_string();

		Out.Family = "VSCodeType".to_string();

		Out.Source = "Store::Upstream::VSCodeType".to_string();

		Out.Tests = Contribution_Tests.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Upstream version shape: one row per FactSnapshot upstream version ---
	if let Ok(Manifest) =
		Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path)
	{
		if !Manifest.Upstream.Version.trim().is_empty() {
			let mut Out = Row::Base::Fn(
				Kind::Enum::BuildDerivation,
				Pattern::Enum::Derivation,
				"Version",
				&Manifest.Upstream.Version,
				"Store::Upstream::FactSnapshot",
			);

			Out.TypeSignature = format!(
				"UpstreamVersion<{}@{}>",
				Manifest.Upstream.Version, Manifest.Upstream.Digest
			);

			Out.Direction = "Local".to_string();

			Out.Codec = "None".to_string();

			Out.Owner = "Rest".to_string();

			Out.ReplyPolicy = "None".to_string();

			Out.EffectPolicy = "None".to_string();

			Out.Guard = "OwnerGate".to_string();

			Out.SessionScope = "Stateless".to_string();

			Out.Capability = "TierUpstream".to_string();

			Out.Tier = "All".to_string();

			Out.Family = "Version".to_string();

			Out.Source = "Store::Upstream::FactSnapshot".to_string();

			Out.Tests = Contribution_Tests.to_string();

			Out.State = State::Lifecycle::Enum::Described;

			Out.Implementation = State::Implementation::Enum::Native;

			Out.Verification = State::Verification::Enum::Static;

			Out.Weight = 1;

			Rows.push(Out);
		}
	}

	// --- FeatureCore graph nodes: capabilities, features, profiles, gates and
	// projections ---
	let Feature_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::FeatureGraph,
	)
	.map_err(|Why| format!("surface-descriptor: FeatureGraph rows: {Why}"))?;

	for Row in &Feature_Rows {
		let Some((Prefix, Rest)) = Row.Key.split_once('/') else {
			continue;
		};

		if Prefix == "Edge" {
			continue;
		}

		let mut Out = Row::Base::Fn(
			Kind::Enum::BuildDerivation,
			Pattern::Enum::Derivation,
			Prefix,
			Rest,
			"Maintain.FeatureCore@FeatureGraph",
		);

		Out.TypeSignature = format!("FeatureGraph<{Prefix}:{Rest}>");

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Maintain".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Stateless".to_string();

		Out.Capability = match Prefix == "Capability" {
			true => Rest.to_string(),

			false => String::new(),
		};

		Out.Tier = "All".to_string();

		Out.Family = Prefix.to_string();

		Out.Source = "Store::Derived::FeatureGraph".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Native;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = match Prefix {
			"Capability" => 3,

			"Feature" => 2,

			_ => 1,
		};

		Rows.push(Out);

		if Prefix == "Capability" {
			let Name = Rest.strip_prefix("Tier.").unwrap_or(Rest);

			let Domain = Cell::TextValue::Fn(Row, "Domain");

			let Default = Cell::TextValue::Fn(Row, "Default");

			let Strategy_Key = Cell::TextValue::Fn(Row, "Strategy");

			let Strategy_Value = Service::Strategy_Parse(&Strategy_Key)
				.unwrap_or(FeatureStrategy::UpstreamTypeScriptShim);

			let Surface_Kind = Service::Surface_Kind_Of(
				Name,
				&Domain,
				&Default,
				Strategy_Value,
			);

			let Surface_Pattern =
				Service::Pattern_Of(Name, &Domain, &Default, Strategy_Value);

			let Host = Service::Host_Of(&Default, Strategy_Value);

			let Gate_Key = Cell::TextValue::Fn(Row, "TierGate");

			let Tier_Default = Service::Tier_Default(Name, &Default);

			let mut Service_Row = Row::Base::Fn(
				Surface_Kind,
				Surface_Pattern,
				"Service",
				Name,
				"Maintain.FeatureCore@ServicePlan",
			);

			Service_Row.TypeSignature = format!(
				"Service<{Name}>({Domain}:{Tier_Default};{Host};{Strategy_Key})"
			);

			Service_Row.Direction = match Surface_Kind {
				Kind::Enum::ExternalProtocol | Kind::Enum::HostBoundaryIPC => {
					"ClientToHost"
				},

				Kind::Enum::State => "Local",

				_ => "Bidirectional",
			}
			.to_string();

			Service_Row.Request = Domain.clone();

			Service_Row.Response = "Result".to_string();

			Service_Row.Codec = match Surface_Kind {
				Kind::Enum::ExternalProtocol => "Contract::CrossLanguage",

				Kind::Enum::State => "Hosted::Persistence",

				_ => "Hosted::Boundary",
			}
			.to_string();

			Service_Row.Owner =
				Service::Owner_Of(&Domain, &Default, Strategy_Value)
					.to_string();

			Service_Row.ReplyPolicy = match Surface_Pattern {
				Pattern::Enum::RequestResponse | Pattern::Enum::Command => {
					"Reply"
				},

				_ => "None",
			}
			.to_string();

			Service_Row.EffectPolicy = "None".to_string();

			Service_Row.Guard = format!("OwnerGate:{Host};Tier:{Gate_Key}");

			Service_Row.SessionScope = match Surface_Kind {
				Kind::Enum::State => "Global",

				_ => "Session",
			}
			.to_string();

			Service_Row.Capability = Name.to_string();

			Service_Row.Tier = Tier_Default;

			Service_Row.Family = "Service".to_string();

			Service_Row.Source = "Store::Derived::FeatureGraph".to_string();

			Service_Row.Tests =
				"Element/Maintain/Configuration/Source/FeatureCore/Tests.rs"
					.to_string();

			Service_Row.Implementation =
				Service::Implementation_Of(&Default, Strategy_Value);

			Service_Row.Verification = match Service_Row.Implementation {
				State::Implementation::Enum::Disabled => {
					State::Verification::Enum::None
				},

				_ => State::Verification::Enum::Static,
			};

			Rows.push(Service_Row);
		}
	}

	// --- DecisionPolicy operation classes: Derivation/Policy rows derived from
	// the single authored Hosted::Backoff::Policy::Operation_Classes table ---
	for Class in Hosted::Backoff::Policy::Operation_Classes {
		let mut Out = Row::Base::Fn(
			Kind::Enum::BuildDerivation,
			Pattern::Enum::Derivation,
			"OperationClass",
			Class.Class,
			"Hosted.Backoff.Policy#Operation_Classes",
		);

		Out.TypeSignature = format!(
			"OperationClass<{}>(timeout_ms={},retry_ms={})",
			Class.Class, Class.Timeout_Milliseconds, Class.Retry_Milliseconds
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Hosted".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = format!(
			"TimeoutMs={};RetryMs={}",
			Class.Timeout_Milliseconds, Class.Retry_Milliseconds
		);

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Stateless".to_string();

		Out.Capability = "TierPolicy".to_string();

		Out.Tier = "All".to_string();

		Out.Family = "Policy".to_string();

		Out.Source = "Hosted::Backoff::Policy::Operation_Classes".to_string();

		Out.Tests =
			"Element/Maintain/DecisionPolicy/Source/Tests.rs".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Native;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- vscode.d.ts declarations: ExtensionAPI rows ---
	let Dts_Rows = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
		.map_err(|Why| {
			format!("surface-descriptor: vscode.d.ts surface rows: {Why}")
		})?;

	for Dts in &Dts_Rows {
		let Member = format!("{}#{}", Dts.Name, Dts.Index);

		Rows.push(Row::VSCodeAPI::Fn(
			&Dts.Namespace,
			&Member,
			&Dts.Name,
			"Store::Upstream::VSCodeDTSSurface",
			"Rest.Fact.Upstream.VSCodeDTSSurface",
		));
	}

	// Verify the canonical VSCodeDTSSurface projection covers every typed
	// VSCodeAPI key. A typed key without a canonical row refuses derivation;
	// no typed-only surface row is synthesized here.
	let API_Rows = Store::Upstream::VSCodeAPI::Read(&Store_Path)
		.map_err(|Why| format!("surface-descriptor: vscode API rows: {Why}"))?;

	let API_Endpoints: std::collections::BTreeSet<String> = Dts_Rows
		.iter()
		.map(|Dts| format!("{}.{}", Dts.Namespace, Dts.Name))
		.collect();

	let mut Uncovered_Keys: Vec<String> = Vec::new();

	for API in &API_Rows {
		if !API.Key.is_empty() && !API_Endpoints.contains(API.Key.as_str()) {
			Uncovered_Keys.push(API.Key.clone());
		}
	}

	Uncovered_Keys.sort();

	if !Uncovered_Keys.is_empty() {
		return Err(format!(
			"surface-descriptor: {} typed VSCodeAPI key(s) have no canonical VSCodeDTSSurface row: {}",
			Uncovered_Keys.len(),
			Uncovered_Keys.join(", ")
		));
	}

	// --- Air daemon gRPC service: ExternalProtocol / RequestResponse rows
	// derived from the first-party proto surface
	// (`Element/Air/Proto/Air.proto`).
	let Air_Proto_Path = LandRoot.join("Element/Air/Proto/Air.proto");

	let Air_Digest = Hosted::Digest::Stream::Read(&Air_Proto_Path)
		.map(|(Digest, _)| Digest)
		.unwrap_or_default();

	let Air_Source = match Air_Digest.is_empty() {
		true => String::from("Element/Air/Proto/Air.proto"),

		false => format!("Element/Air/Proto/Air.proto#{Air_Digest}"),
	};

	for (RPC, Request_Type, Response_Type) in
		Parse::AirServiceRPCs::Fn(&Air_Proto_Path)?
	{
		let mut Row = Row::Base::Fn(
			Kind::Enum::ExternalProtocol,
			Pattern::Enum::RequestResponse,
			"AirService",
			&RPC,
			&Provenance,
		);

		Row.TypeSignature =
			format!("AirService.{RPC}({Request_Type}) -> {Response_Type}");

		Row.Direction = "ClientToHost".to_string();

		Row.Request = Request_Type;

		Row.Response = Response_Type;

		Row.Codec = "Contract::CrossLanguage".to_string();

		Row.Owner = "Mountain".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability =
			Classify::CapabilityOfKind::Fn(Kind::Enum::ExternalProtocol)
				.to_string();

		Row.Tier =
			Classify::TierOfKind::Fn(Kind::Enum::ExternalProtocol).to_string();

		Row.Family = "AirService".to_string();

		Row.Source = Air_Source.clone();

		Row.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = State::Implementation::Enum::Bridge;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1;

		Rows.push(Row);
	}

	// --- Terminal shell-integration script resources: BuildDerivation /
	// Derivation rows derived from the bundled Mountain scripts (no hand list).
	let Shell_Directory =
		LandRoot.join("Element/Mountain/scripts/shell-integration");

	if let Ok(Entries) = std::fs::read_dir(&Shell_Directory) {
		let mut Paths: Vec<std::path::PathBuf> = Entries
			.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
			.collect();

		Paths.sort();

		for Path in Paths {
			if !Path.is_file() {
				continue;
			}

			let Name = Path
				.file_name()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_string();

			if Name.is_empty() {
				continue;
			}

			let Text = std::fs::read_to_string(&Path).map_err(|Why| {
				format!("surface-descriptor: read {}: {Why}", Path.display())
			})?;

			let mut Sequences: Vec<&str> = Vec::new();

			for (Marker, Label) in [
				("633;A", "A"),
				("633;B", "B"),
				("633;C", "C"),
				("633;D", "D"),
				("633;E", "E"),
				("P;Cwd", "P;Cwd"),
				("EnvSingle", "EnvSingle"),
				("VSCODE_NONCE", "Nonce"),
			] {
				if Text.contains(Marker) {
					Sequences.push(Label);
				}
			}

			let mut Mut_Row = Row::Base::Fn(
				Kind::Enum::BuildDerivation,
				Pattern::Enum::Derivation,
				"ShellIntegration",
				&Name,
				&Provenance,
			);

			Mut_Row.TypeSignature = format!(
				"ShellIntegration(script={Name}; sequences={}; nonce={})",
				Sequences.join(","),
				Sequences.contains(&"Nonce")
			);

			Mut_Row.Direction = "Local".to_string();

			Mut_Row.Codec = "None".to_string();

			Mut_Row.Owner = "Mountain".to_string();

			Mut_Row.ReplyPolicy = "None".to_string();

			Mut_Row.EffectPolicy = "None".to_string();

			Mut_Row.Guard = "OwnerGate:Mountain".to_string();

			Mut_Row.SessionScope = "Stateless".to_string();

			Mut_Row.Capability = "Terminal".to_string();

			Mut_Row.Tier = "Mountain".to_string();

			Mut_Row.Family = "TerminalShell".to_string();

			Mut_Row.Source =
				format!("Element/Mountain/scripts/shell-integration/{Name}");

			Mut_Row.Tests =
				"Element/Sky/Test/TerminalBridge.test.ts".to_string();

			Mut_Row.Certificate =
				"Maintain.DeriveTransport.Transport.Project.SurfaceDescriptor"
					.to_string();

			Mut_Row.State = State::Lifecycle::Enum::Verified;

			Mut_Row.Implementation = State::Implementation::Enum::Native;

			Mut_Row.Verification = State::Verification::Enum::Static;

			Mut_Row.Weight = 1;

			Rows.push(Mut_Row);
		}
	}

	// --- Chat/LanguageModel capability rows: the stock workbench and the
	// extension host own chat and language models 1:1. Upstream vscode.d.ts
	// namespaces declare the capability; the workbench activates it only when
	// an installed extension registers a default chat participant with a model
	// provider, so the honest unavailable state is stock behavior. Land ships
	// no `defaultChatAgent`, no Copilot extension (Rest's `Exclude::BuiltIn`
	// `Decision::Proprietary`) and no model backend. These rows are stock
	// capabilities, never disabled.
	for (Namespace, Capability) in [("chat", "Chat"), ("lm", "LanguageModel")] {
		if !Dts_Rows.iter().any(|Row| Row.Namespace == Namespace) {
			continue;
		}

		let mut Out = Row::Base::Fn(
			Kind::Enum::WorkbenchService,
			Pattern::Enum::LocalOnly,
			"Capability",
			Capability,
			"Store::Upstream::VSCodeDTSSurface",
		);

		Out.TypeSignature = format!(
			"StockCapability<{Capability}>(stock workbench + ext-host providers; no defaultChatAgent; no Land model backend)"
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = format!("Tier{Capability}");

		Out.Tier = "Stock".to_string();

		Out.Family = "Capability".to_string();

		Out.Source = "Store::Upstream::VSCodeDTSSurface".to_string();

		Out.Tests = "Element/Maintain/Test/Codegen/TransportManifest/Contract/ChatAI_Policy_Covered.rs"
			.to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Stock;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 2;

		Rows.push(Out);
	}

	// --- AgentHost disabled capability row: the stock agent-host channels live
	// in the Electron shared process and electron-browser main process. Land
	// ships neither, so the remote agent-host session feature is one explicit
	// typed Disabled capability derived from the channel table (never
	// Missing/Stub and never a silent no-op).
	let Agent_Host_Channels: usize = Common::IPC::Channel::Route::StockChannel
		.iter()
		.filter(|Row| Row.1 == "AgentHostAbsent")
		.count();

	if Agent_Host_Channels > 0 {
		let mut Out = Row::Base::Fn(
			Kind::Enum::WorkbenchService,
			Pattern::Enum::LocalOnly,
			"Capability",
			"AgentHost",
			"Common::IPC::Channel::Route::StockChannel",
		);

		Out.TypeSignature = format!(
			"DisabledCapability<AgentHost>({Agent_Host_Channels} stock main-process agent-host channels: Electron shared-process and electron-browser services not shipped)"
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "None".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "Disabled".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierAgentHost".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "DisabledCapability".to_string();

		Out.Source = "Common::IPC::Channel::Route::StockChannel".to_string();

		Out.Tests = "Element/Maintain/Test/Codegen/TransportManifest/Contract/ChatAI_Policy_Covered.rs"
			.to_string();

		Out.State = State::Lifecycle::Enum::Owned;

		Out.Implementation = State::Implementation::Enum::Disabled;

		Out.Verification = State::Verification::Enum::None;

		Out.Weight = 2;

		Rows.push(Out);
	}

	// --- Settings-policy rows: none. Mountain injects no policy setting into
	// User/settings.json: workspace trust runs through the stock workbench
	// trust flow with the upstream `security.workspace.trust.enabled` default
	// (`true`), and chat/language models stay stock-enabled. A row is emitted
	// only when a hand-authored settings policy owns a key, which is no longer
	// the case.

	// --- No-renderer-sink route policy rows: one typed Disabled policy row per
	// route/preset whose build has no renderer relay sink, derived from
	// Common::Surface::Policy (which derives every route from
	// Common::Domain::Route::Routes). The row carries ReplyPolicy
	// RefuseNoRenderer so a renderer-reply surface on that route refuses with
	// the typed no-sink error instead of forwarding into Mountain.
	for No_Sink in Common::Surface::Policy::NoSink_Routes() {
		let Member = format!("NoRendererSink:{}", No_Sink.Route);

		let mut Out = Row::Base::Fn(
			Kind::Enum::WorkbenchService,
			Pattern::Enum::Command,
			"Capability",
			&Member,
			"Common::Surface::Policy",
		);

		Out.TypeSignature = format!(
			"NoRendererSink<{}>(shell={};workbench={};extensionHost={};transport={})",
			No_Sink.Route,
			No_Sink.Shell,
			No_Sink.Workbench,
			No_Sink.ExtensionHost,
			No_Sink.Transport
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "Hosted::Boundary".to_string();

		Out.Owner = "StockRenderer".to_string();

		Out.ReplyPolicy = No_Sink.ReplyPolicy.As_Str().to_string();

		Out.EffectPolicy = "Disabled".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Window".to_string();

		Out.Capability = "TierWorkbench".to_string();

		Out.Tier = "Stock".to_string();

		Out.Family = "NoRendererSink".to_string();

		Out.Source = "Common::Surface::Policy::NoSink_Routes".to_string();

		Out.Tests = "Element/Maintain/Test/Codegen/TransportManifest/Coverage/Policy_Rows_Covered.rs".to_string();

		Out.State = State::Lifecycle::Enum::Owned;

		Out.Implementation = State::Implementation::Enum::Disabled;

		Out.Verification = State::Verification::Enum::None;

		Out.Weight = 1;

		Rows.push(Out);
	}

	// --- Product identity and build-only environment input rows: derived from
	// the single ProductIdentity and Hosted::Environment::Registry owners ---
	Rows.extend(EnvironmentIdentity::Rows(&Provenance));

	// --- Built-in extension shipping/proposal/package-closure policy rows:
	// derived from Store::Upstream::ContributionExtension,
	// Rest::Exclude::BuiltIn and upstream product.json ---
	Rows.extend(BuiltInPolicy::Rows(&Store_Path, LandRoot, &Provenance)?);

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Validate::Rows(&Rows)?;

	let Rows: Vec<Common::Notice::SurfaceDescriptor> = Rows
		.into_iter()
		.map(|Body| {
			Common::Notice::SurfaceDescriptor::From_Body(Body.ID.clone(), Body)
		})
		.collect();

	for Row in &Rows {
		Validate::Notice_Row(Row)?;
	}

	Ok(Rows)
}

use std::path::Path;

use ::FeatureCore::{Model::Strategy as FeatureStrategy, Service};
use Common::Surface::{Kind, Pattern, State, Validate};

use super::{
	BuiltInPolicy,
	Cell,
	Classify,
	CommandDispatch,
	EnvironmentIdentity,
	Identifier,
	LanguageFeature,
	Parse,
	Row,
};
