//! # DeriveTransport::Transport::Project::SurfaceDescriptor: the canonical SurfaceDescriptor projection
//!
//! ## Contract
//!
//! - `Fn(Model, LandRoot) -> Result<Vec<Common::Notice::SurfaceDescriptor>,
//!   String>` projects one canonical `Common::Notice::SurfaceDescriptor`
//!   (`Container<SurfaceKind>` / `Row<SurfaceKind>`: `NoticeID` identity +
//!   `Body: Surface::Descriptor::Struct`) row per typed VS Code surface member
//!   from the existing owners: transport manifest entries and channels, derived
//!   `MainThreadProtocol` rows, EffectClaims rows, derived `Surface` rows,
//!   `ProviderRegistration` families, `ObjectOwnership` families, `ContextKey`
//!   rows, `FeatureGraph` nodes, `VSCodeDTSSurface` declarations (every
//!   top-level namespace, including ambient declarations without `export`)
//!   verified against the typed `VSCodeAPI` keys so every typed key has a
//!   canonical row and an uncovered key refuses derivation (never an API-only
//!   routing descriptor), the Air daemon gRPC `AirService` RPCs parsed from
//!   `Element/Air/Proto/Air.proto` (ExternalProtocol / RequestResponse rows; no
//!   hand table) and one capability `Service` row per FeatureCore capability
//!   classified by the one `FeatureCore::Service` owner
//!   (Kind/Pattern/Owner/Tier/Host/Strategy/Implementation; Family `Service`).
//! - Command rows project the Rest contribution dispatch rows
//!   (`Store::Derived::ContributionRegistry` keys `Command/*`) through
//!   `CommandDispatch::Rows`: one `Contribution:Command.<ID>` row per unique
//!   command id with `Provider` = dispatch class, `ReplyPolicy` = reply shape,
//!   `Owner` = mapped owning plane, `Guard` = `OwnerGate:<dispatch owner>`
//!   (`;Reason:<reason>` when typed), `Match` = `Source:<source>;Side:<merged
//!   side>`, `Tile` = `Command`, and Disabled rows as Implementation Disabled /
//!   State Owned / Verification None; missing, duplicate, unbound or stale
//!   dispatch rows refuse the derivation.
//! - Every row carries the closed `SurfaceKind` and `Pattern`, the typed
//!   address `<SurfaceKind>:<Shape>.<Member>`, TS/contract type signature,
//!   owner, codec, reply/effect/guard/scope policy, capability/tier,
//!   provenance, tests anchor, family/source, Verified Contract Unit state
//!   (`State`, `Implementation`, `Verification`) and portable `Weight`.
//! - Policy rows formerly projected by the retired DispatchGraph live here:
//!   - `SwallowPolicy` rows (Shape `Swallow`, Member = pattern, Family
//!     `SwallowPolicy`) carry the routing label `SWALLOW:<Owner>` or
//!     `DISCARD:<Owner>` in `Guard` and `SwallowPolicy` in `EffectPolicy`;
//!   - `SkyEvent` rows (Shape `SkyEvent`, Member = wire, Family `SkyEvent`) are
//!     the Sky bridge/dispatch event rows;
//!   - `Reverse` rows carry the proxy ID in `Handle` and the proxy interface in
//!     `Key` for `ReactorSchema::Reverse` / `ReactorParity`;
//!   - `DisablePolicy` rows project `Common::Disable::Policy` (3 Witness
//!     selections + 2 Retained suffixes) as `Implementation::Disabled`,
//!     `State::Owned`, `Verification::None` owned disable decisions (`Owner`
//!     Rest, `Source` `Common::Disable::Policy`);
//!   - `BuiltInShippingPolicy` rows (`BuiltInPolicy::Rows`) project one row per
//!     upstream built-in extension and one per upstream `product.json`
//!     `builtInExtensions` pin from `Store::Upstream::ContributionExtension`,
//!     the typed `Rest::Exclude::BuiltIn` shipping decision and upstream
//!     `product.json` (`proposals` grant policy,
//!     `builtInExtensionsEnabledWithAutoUpdates`, package-closure fields).
//! - `ProductIdentity` and `EnvironmentInput` rows
//!   (`EnvironmentIdentity::Rows`) project one row per
//!   `Common::Generated::ProductIdentity::Identity_Fields` field from the
//!   product identity projection and one row per
//!   `Hosted::Environment::Registry` `Scope::Baked` build-only input.
//! - Derived `Surface` rows classify effective provider: an `Override` row from
//!   `ExtensionAPI` (manual-tile `Native`, tile/handler `Relay`, typed
//!   `Discard` disabled decision, explicit `Passthrough`) sets `RowState`
//!   `Override`; `Native` is native glue (`Implementation::Native`), `Relay` is
//!   the shared-owner bridge (`Implementation::Bridge`), `Discard` is an
//!   explicit typed `Disabled` decision (`State::Owned`, `Verification::None`,
//!   effect policy `Disabled`) and every other provider is stock-owned. No-sink
//!   route policy rows (`Family` `NoRendererSink`, `Shape` `Capability`,
//!   `Member` `NoRendererSink:<Route>`) come from
//!   `Common::Surface::Policy::NoSink_Routes` and carry `ReplyPolicy`
//!   `RefuseNoRenderer`; the route-local `AwaitRenderer` MainThread rows carry
//!   the same typed refusal reply policy.
//! - `Derived::Rows` maps the same rows to
//!   `Store::Derived::Kind::SurfaceDescriptor` rows plus one `Summary`
//!   measurement row, one `RowKind = Edge` row per universal Graph edge and one
//!   `GraphSummary` row; `RenderRust` and `RenderTs` emit the typed Rust and
//!   TypeScript projections from the same rows and append the universal Graph
//!   edges (`SurfaceGraph`), typed edge accessors, graph evaluator and consumer
//!   OwnerGate/Router/Codec/EffectLedger lookups.
//! - The canonical `VSCodeAPI` family derives from the `VSCodeDTSSurface` pairs
//!   (every top-level namespace, including ambient ones without `export`, keeps
//!   its overload-indexed row identity) and verifies every
//!   `Store::Upstream::VSCodeAPI` typed key has a canonical pair. An uncovered
//!   typed key refuses derivation; no typed-only surface row is synthesized and
//!   no API-only routing descriptor exists.
//! - `MUST` derive only from upstream facts and existing typed owners; no
//!   hand-maintained descriptor table exists (mechanism: reads
//!   `Store::Upstream` and `Store::Derived` plus Common tables).
//!
//! ## Limits
//!
//! - Descriptor derivation only; emission and publishing live in
//!   `CodegenTransport::Output::Transport::Fn` and validation lives in
//!   `Common::Surface::Validate`.
//! - Every row's `Provenance` carries the stored upstream fact identity
//!   (`upstream=<version>@<digest>` from `Store::Upstream::FactSnapshot`) when
//!   known; version overlays are classified by
//!   `Rest::Fact::Upstream::Compatibility` (universal
//!   `Common::Surface::Gap::Graph` nodes/edges), never a hand-maintained
//!   version table.

use std::path::Path;

use ::FeatureCore::{Model::Strategy as FeatureStrategy, Service};
use Common::Surface::{Kind, Measurement, Pattern, State, Validate};

#[path = "SurfaceDescriptor/BuiltInPolicy.rs"]
pub mod BuiltInPolicy;

#[path = "SurfaceDescriptor/CommandDispatch.rs"]
pub mod CommandDispatch;

#[path = "SurfaceDescriptor/EnvironmentIdentity.rs"]
pub mod EnvironmentIdentity;

/// Derive one SurfaceDescriptor row per typed VS Code surface member.
pub fn Fn(
	Model: &super::Model::ProjectModelRow,

	LandRoot: &Path,
) -> Result<Vec<Common::Notice::SurfaceDescriptor>, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut Rows: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	let Wire_Owners = Wire_Owner_Map(LandRoot);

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
			Entry_Kind(&EntryRow.NoticeID, EntryRow.Body.Kind);

		let (Shape, Member) = match EntryRow.NoticeID.starts_with("SkyEvent/") {
			true => {
				(String::from("SkyEvent"), EntryRow.Body.Handler.Wire.clone())
			},

			false => Split_ID(&EntryRow.NoticeID),
		};

		let mut Row =
			Base(KindValue, PatternValue, &Shape, &Member, &Provenance);

		Row.TypeSignature = match EntryRow.NoticeID.starts_with("SkyEvent/") {
			true => format!("SkyEvent<{}>", EntryRow.Body.Handler.Wire),

			false => {
				format!(
					"{}.{}({}) -> {}",
					Shape,
					Member,
					EntryRow.Body.Handler.Wire,
					Reply_Class(EntryRow.Body.Kind)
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

		Row.Response = Reply_Class(EntryRow.Body.Kind).to_string();

		Row.Event = match EntryRow.Body.Kind {
			Common::Transport::Manifest::Entry::Kind::Event
			| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
				"Event".to_string()
			},

			_ => "None".to_string(),
		};

		Row.Codec = Codec_Of_Wire(EntryRow.Body.Wire).to_string();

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

		Row.Capability = Capability_Of_Kind(KindValue).to_string();

		Row.Tier = Tier_Of_Kind(KindValue).to_string();

		// Capability attribution from the single IPC route-tier owner
		// (`Common::IPC::Channel::Route::Tier`) and the canonical FeatureCore
		// capability row. Applies to IPC wires and handler entries (including
		// bare camelCase handler wires such as `treeView`); owner, guard, tier
		// default and implementation policy are derived from
		// FeatureCore::Service.
		let mut Capability_Attributed = false;

		if let Some(Capability) = Tier_Capability_Of(EntryRow.Body.Wire.AsStr())
		{
			if let Some(Cap) =
				::FeatureCore::Registry::Find_Capability(Capability)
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

			false => Shape_Prefix(&EntryRow.NoticeID),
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
				Tier_Capability_Of(EntryRow.Body.Wire.AsStr())
			{
				if let Some(Cap) =
					::FeatureCore::Registry::Find_Capability(Capability)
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
	for (Wire, Method, Class, Detail) in Native_Host_Method_Map(LandRoot) {
		if Covered_Wires.contains(&Wire) {
			continue;
		}

		let mut Row = Base(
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

		let mut Row =
			Base(KindValue, Pattern::Enum::Stream, "Channel", ID, &Provenance);

		Row.TypeSignature = format!("Channel<{ID}>");

		Row.Direction = "Bidirectional".to_string();

		Row.Event = "ChannelEvent".to_string();

		Row.Codec = Codec_Of_Wire(Channel.Body.Wire).to_string();

		Row.Owner = Tier_Of_Kind(KindValue).to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = Capability_Of_Kind(KindValue).to_string();

		Row.Tier = Tier_Of_Kind(KindValue).to_string();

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
		let Shape = Cell_Text_Value(Row, "Shape");

		let Method = match Cell_Text(Row, "Method") {
			true => Cell_Text_Value(Row, "Method"),

			false => Row.Key.clone(),
		};

		if Shape.is_empty() || Method.is_empty() {
			continue;
		}

		let Event = Cell_Flag(Row, "Event");

		let PatternValue = match Event {
			true => Pattern::Enum::Event,

			false => Pattern::Enum::RequestResponse,
		};

		let mut Out = Base(
			Kind::Enum::MainThreadProtocol,
			PatternValue,
			&Shape,
			&Method,
			"Maintain.Codegen.MainThreadProtocol",
		);

		let Request = Cell_Text_Value(Row, "Request");

		let Response = Cell_Text_Value(Row, "Response");

		Out.TypeSignature =
			format!("{Shape}.{Method}({Request}) -> {Response}");

		Out.Direction = "Bidirectional".to_string();

		Out.Request = Request;

		Out.Response = Response;

		Out.Event = match Event {
			true => "Event".to_string(),

			false => "None".to_string(),
		};

		Out.Codec = match Cell_List(Row, "TypeNames").is_empty() {
			true => "Hosted::Boundary".to_string(),

			false => "Contract::CrossLanguage".to_string(),
		};

		Out.Owner = match Cell_Text(Row, "Owner") {
			true => Cell_Text_Value(Row, "Owner"),

			false => "StockRenderer".to_string(),
		};

		Out.ReplyPolicy = match Cell_Flag(Row, "RequiresReplyRouting") {
			true => "RefuseNoRenderer".to_string(),

			false => "NoReply".to_string(),
		};

		Out.EffectPolicy = match Cell_Text(Row, "SideEffect") {
			true => Cell_Text_Value(Row, "SideEffect"),

			false => "None".to_string(),
		};

		Out.Guard = match Cell_Text(Row, "Guard") {
			true => Cell_Text_Value(Row, "Guard"),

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

		let mut Out = Base(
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

		let RowKind = Cell_Text_Value(Row, "RowKind");

		let Surface = match Cell_Text(Row, "Surface") {
			true => Cell_Text_Value(Row, "Surface"),

			false => Row.Key.clone(),
		};

		let Tile = Cell_Text_Value(Row, "Tile");

		let Match = Cell_Text_Value(Row, "Match");

		let Provider = Cell_Text_Value(Row, "Provider");

		let State = Cell_Text_Value(Row, "State");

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
						Cell_Text_Value(Row, "Reason"),
						Cell_Text_Value(Row, "Evidence"),
					),
				);
			},

			"Native" => {
				Native_Surface.push((
					Surface,
					Cell_Text_Value(Row, "Kind"),
					Cell_Text_Value(Row, "Args"),
					Cell_Text_Value(Row, "Result"),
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

		let mut Out = Base(
			KindValue,
			PatternValue,
			&Shape,
			&Member,
			"Maintain.Codegen.Surface",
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

		if let Some(Capability) = Capability_Of_Surface_Member(&Member) {
			if let Some(Cap) =
				::FeatureCore::Registry::Find_Capability(Capability)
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

		let mut Out = Base(
			KindValue,
			PatternValue,
			"SurfaceNative",
			&Member,
			"Maintain.Codegen.Surface@Native",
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

		if let Some(Capability) = Capability_Of_Surface_Member(&Member) {
			if let Some(Cap) =
				::FeatureCore::Registry::Find_Capability(Capability)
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
		let mut Out = Base(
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

		let mut Out = Base(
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
		let mut Out = Base(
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
		let mut Out = Base(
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
	Rows.extend(Language_Feature_Provider_Rows(&Store_Path, LandRoot)?);

	// --- ObjectOwnership families ---
	for OwnershipRow in Common::ObjectOwnership::Table::Rows {
		let Slug = OwnershipRow.Family.As_Str();

		let mut Out = Base(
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
	for Context_Key in Common::Generated::ContextKey::CONTEXT_KEYS {
		let mut Out = Base(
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

		Out.Source = "Common::Generated::ContextKey::CONTEXT_KEYS".to_string();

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

		let mut Out = Base(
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

		let mut Out = Base(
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

		let mut Out = Base(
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
		if Common::Generated::ContextKey::CONTEXT_KEYS
			.iter()
			.any(|Each| *Each == Context.ID.as_str())
		{
			continue;
		}

		let mut Out = Base(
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
		let mut Out = Base(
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
		let mut Out = Base(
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

		let mut Out = Base(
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

		let mut Out = Base(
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
		let mut Out = Base(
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
			let mut Out = Base(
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

		let mut Out = Base(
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

			let Domain = Cell_Text_Value(Row, "Domain");

			let Default = Cell_Text_Value(Row, "Default");

			let Strategy_Key = Cell_Text_Value(Row, "Strategy");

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

			let Gate_Key = Cell_Text_Value(Row, "TierGate");

			let Tier_Default = Service::Tier_Default(Name, &Default);

			let mut Service_Row = Base(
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
		let mut Out = Base(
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

		Rows.push(VSCodeAPI_Row(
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

	for (RPC, Request_Type, Response_Type) in Air_Service_RPCs(&Air_Proto_Path)?
	{
		let mut Row = Base(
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
			Capability_Of_Kind(Kind::Enum::ExternalProtocol).to_string();

		Row.Tier = Tier_Of_Kind(Kind::Enum::ExternalProtocol).to_string();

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

			let mut Mut_Row = Base(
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

		let mut Out = Base(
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
		let mut Out = Base(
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

		let mut Out = Base(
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

/// Parse the Air daemon gRPC service RPCs from the first-party proto source.
///
/// Returns `(RPC name, Request type, Response type)` in declaration order for
/// every `rpc` inside `service AirService { ... }`; a streaming marker is
/// stripped from the message type name.
fn Air_Service_RPCs(
	Proto_Path: &Path,
) -> Result<Vec<(String, String, String)>, String> {
	let Text = std::fs::read_to_string(Proto_Path).map_err(|Why| {
		format!("surface-descriptor: read {}: {Why}", Proto_Path.display())
	})?;

	let mut Out: Vec<(String, String, String)> = Vec::new();

	let mut Inside = false;

	for Line in Text.lines() {
		let Trimmed = Line.split("//").next().unwrap_or("").trim();

		if !Inside {
			if Trimmed.starts_with("service AirService") {
				Inside = true;
			}

			continue;
		}

		if Trimmed.starts_with('}') {
			break;
		}

		let Some(Rest) = Trimmed.strip_prefix("rpc ") else {
			continue;
		};

		let Some((Name, Tail)) = Rest.split_once('(') else {
			continue;
		};

		let Some((Request, After)) = Tail.split_once(')') else {
			continue;
		};

		let Some((_, Response_Tail)) = After.split_once("returns") else {
			continue;
		};

		let Some((Response_Inner, _)) = Response_Tail.split_once('(') else {
			continue;
		};

		let Some((Response, _)) = Response_Inner.split_once(')') else {
			continue;
		};

		let RPC = Name.trim().to_string();

		let Request_Type =
			Request.trim().trim_start_matches("stream ").trim().to_string();

		let Response_Type =
			Response.trim().trim_start_matches("stream ").trim().to_string();

		if RPC.is_empty() || Request_Type.is_empty() || Response_Type.is_empty()
		{
			continue;
		}

		Out.push((RPC, Request_Type, Response_Type));
	}

	if Out.is_empty() {
		return Err(format!(
			"surface-descriptor: {} declares no AirService rpc",
			Proto_Path.display()
		));
	}

	Ok(Out)
}

/// The tier capability whose Route::Tier prefix governs one IPC wire, if any.
fn Tier_Capability_Of(Wire: &str) -> Option<&'static str> {
	let Prefix = Wire
		.split(|Each: char| Each == ':' || Each == '.')
		.next()
		.unwrap_or("");

	let Exact = Common::IPC::Channel::Route::Tier
		.iter()
		.find(|(Name, _)| *Name == Prefix)
		.map(|(_, Capability)| *Capability);

	if Exact.is_some() {
		return Exact;
	}

	// Bare camelCase handler wires (`treeView`) carry no separator; match the
	// longest route-tier prefix they start with.
	Common::IPC::Channel::Route::Tier
		.iter()
		.filter(|(Name, _)| !Name.is_empty() && Wire.starts_with(*Name))
		.max_by_key(|(Name, _)| Name.len())
		.map(|(_, Capability)| *Capability)
}

/// Derive the capability of a `VSCodeAPI/<namespace>/<member>` surface row from
/// the canonical FeatureCore capability names (`create<Capability>` or an exact
/// member name), never from a hand-maintained per-surface table.
fn Capability_Of_Surface_Member(Member: &str) -> Option<&'static str> {
	let Leaf = Member.rsplit('/').next().unwrap_or(Member);

	let Leaf = Leaf.split('#').next().unwrap_or(Leaf);

	::FeatureCore::Registry::Capabilities()
		.iter()
		.find(|Cap| {
			Leaf == Cap.Name || Leaf.strip_prefix("create") == Some(Cap.Name)
		})
		.map(|Cap| Cap.Name)
}

/// Build one descriptor row with the shared defaults.
/// Derive the LanguageFeatures provider kind and ExtHost protocol rows from
/// upstream VS Code facts: protocol shapes (`ExtHostLanguageFeaturesShape`,
/// `MainThreadLanguageFeaturesShape`, `ExtHost*` proxies), schema `languages`
/// register methods, `vscode.d.ts` surface pairs and the Common `ProviderType`
/// enum variants. No provider list, method list or API key is authored here.
fn Language_Feature_Provider_Rows(
	Store_Path: &Path,

	LandRoot: &Path,
) -> Result<Vec<Common::Surface::Descriptor::Struct>, String> {
	let Protocol =
		Store::Upstream::VSCodeProtocol::Read(Store_Path).map_err(|Why| {
			format!(
				"surface-descriptor: language-feature protocol facts: {Why}"
			)
		})?;

	let Schema =
		Store::Upstream::VSCodeSchema::Read(Store_Path).map_err(|Why| {
			format!("surface-descriptor: language-feature schema facts: {Why}")
		})?;

	let Dts =
		Store::Upstream::VSCodeDTSSurface::Read(Store_Path).map_err(|Why| {
			format!("surface-descriptor: language-feature d.ts facts: {Why}")
		})?;

	let Provider_Source = std::fs::read_to_string(LandRoot.join(
		"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs",
	))
	.map_err(|Why| format!("surface-descriptor: ProviderType source: {Why}"))?;

	let Variants = Provider_Type_Variants(&Provider_Source)?;

	let Tier = ::FeatureCore::Registry::Find_Capability("LanguageFeatures")
		.map(|Each| Each.Default.to_string())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| String::from("Mountain"));

	let Provide_Methods: Vec<String> = Protocol
		.Shape_Methods("ExtHostLanguageFeaturesShape")
		.into_iter()
		.map(|Each| Each.Method.clone())
		.filter(|Name| {
			Name.starts_with("$provide") || Name.starts_with("$prepare")
		})
		.collect();

	let Register_Methods: Vec<String> = Protocol
		.Shape_Methods("MainThreadLanguageFeaturesShape")
		.into_iter()
		.map(|Each| Each.Method.clone())
		.filter(|Name| Name.starts_with("$register"))
		.collect();

	let Language_APIs: Vec<String> = Schema
		.Methods
		.iter()
		.filter(|Each| {
			Each.Owner == "languages"
				&& Each.Name.starts_with("register")
				&& Each.Name.ends_with("Provider")
		})
		.map(|Each| Each.Name.clone())
		.collect();

	let Language_Dts: Vec<String> = Dts
		.iter()
		.filter(|Each| {
			Each.Namespace == "languages"
				&& Each.Name.starts_with("register")
				&& Each.Name.ends_with("Provider")
		})
		.map(|Each| Each.Name.clone())
		.collect();

	let Provide_For = Assign_Methods(
		&Provide_Methods,
		&Variants,
		&["provide", "prepare"],
		&[],
	);

	let Register_For = Assign_Methods(
		&Register_Methods,
		&Variants,
		&["register"],
		&["provider", "support"],
	);

	let API_For =
		Assign_Methods(&Language_APIs, &Variants, &["register"], &["provider"]);

	let Dts_For =
		Assign_Methods(&Language_Dts, &Variants, &["register"], &["provider"]);

	let Provenance = "Maintain.Codegen.Transport@SurfaceDescriptor/1";

	let Tests = "Element/Maintain/Test/Codegen/TransportManifest";

	let mut Out: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	for Variant in &Variants {
		let Provides = Provide_For.get(Variant).cloned().unwrap_or_default();

		let Registers = Register_For.get(Variant).cloned().unwrap_or_default();

		let APIs = API_For.get(Variant).cloned().unwrap_or_default();

		let Api = APIs
			.first()
			.or_else(|| Dts_For.get(Variant).and_then(|Each| Each.first()));

		let Surface = Api.map(|Name| format!("VSCodeAPI/languages/{Name}"));

		let mut Row = Base(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeatures",
			Variant,
			Provenance,
		);

		Row.TypeSignature = format!(
			"Provider<{Variant}>(register: [{}]; invoke: [{}])",
			Registers.join(", "),
			Provides.join(", ")
		);

		Row.Direction = "Bidirectional".to_string();

		Row.Request = Provides.first().cloned().unwrap_or_default();

		Row.Response = "ProviderResult".to_string();

		Row.Handle = "ProviderHandle".to_string();

		Row.Key =
			Api.map(|Name| format!("languages.{Name}")).unwrap_or_default();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.Owner = "Mountain".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = "LanguageFeatures".to_string();

		Row.Tier = Tier.clone();

		Row.Family = "LanguageFeaturesProvider".to_string();

		Row.Source =
			"Store::Upstream::VSCodeProtocol+VSCodeSchema+VSCodeDTSSurface"
				.to_string();

		Row.Tests = Tests.to_string();

		let (StateValue, Implementation) =
			match (Provides.is_empty(), Surface.is_some()) {
				(false, true) => {
					(
						State::Lifecycle::Enum::Described,
						State::Implementation::Enum::Native,
					)
				},

				(false, false) => {
					(
						State::Lifecycle::Enum::Described,
						State::Implementation::Enum::Bridge,
					)
				},

				(true, _) => {
					(
						State::Lifecycle::Enum::Declared,
						State::Implementation::Enum::Missing,
					)
				},
			};

		Row.State = StateValue;

		Row.Implementation = Implementation;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1 + Provides.len() as u32 + Registers.len() as u32;

		Out.push(Row);
	}

	for Proxy in &Protocol.ProxyOrder {
		if !Proxy.Name.starts_with("ExtHost")
			|| Proxy.Name == "ExtHostLanguageFeatures"
		{
			continue;
		}

		let Shape = format!("{}Shape", Proxy.Name);

		let Methods: Vec<String> = Protocol
			.Shape_Methods(&Shape)
			.into_iter()
			.map(|Each| Each.Method.clone())
			.collect();

		let mut Row = Base(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeaturesProtocol",
			&Proxy.Name,
			Provenance,
		);

		Row.TypeSignature =
			format!("Protocol<{}>(methods: [{}])", Shape, Methods.join(", "));

		Row.Direction = "Bidirectional".to_string();

		Row.Request = Shape;

		Row.Response = "ExtHostReply".to_string();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.Owner = "Mountain".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = "LanguageFeatures".to_string();

		Row.Tier = Tier.clone();

		Row.Family = "LanguageFeaturesProtocol".to_string();

		Row.Source = "Store::Upstream::VSCodeProtocol".to_string();

		Row.Tests = Tests.to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = State::Implementation::Enum::Bridge;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1 + Methods.len() as u32;

		Out.push(Row);
	}

	Ok(Out)
}

/// Parse the provider-type variant names with explicit discriminants from the
/// typed owner source.
///
/// The typed owner declares exactly one top-level enum, so the variant set is
/// read from that enum without naming its identifier here; a source with no
/// discriminator enum or more than one is refused.
fn Provider_Type_Variants(Text: &str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Text).map_err(|Error| {
		format!(
			"surface-descriptor: ProviderType source is not valid Rust: {Error}"
		)
	})?;

	let mut Found: Vec<Vec<String>> = Vec::new();

	for Item in File.items {
		let syn::Item::Enum(Item) = Item else {
			continue;
		};

		let Variants: Vec<String> = Item
			.variants
			.into_iter()
			.filter(|Variant| Variant.discriminant.is_some())
			.map(|Variant| Variant.ident.to_string())
			.collect();

		if !Variants.is_empty() {
			Found.push(Variants);
		}
	}

	match Found.len() {
		1 => Ok(Found.remove(0)),

		0 => {
			Err(String::from(
				"surface-descriptor: ProviderType source declares no enum with explicit discriminants",
			))
		},

		_ => {
			Err(String::from(
				"surface-descriptor: ProviderType source declares more than one enum with explicit discriminants",
			))
		},
	}
}

/// Assign each fact method to the variant whose words match best (longest word
/// count, then longest label), so `DocumentRangeSemanticTokens` wins over
/// `SemanticTokens` for the range method and `DocumentRangeFormatting` wins
/// over `DocumentFormatting` for the range formatting method.
fn Assign_Methods(
	Methods: &[String],

	Variants: &[String],

	Strips: &[&str],

	Suffixes: &[&str],
) -> std::collections::BTreeMap<String, Vec<String>> {
	let mut Out: std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	let mut Seen: std::collections::BTreeSet<(String, String)> =
		std::collections::BTreeSet::new();

	for Method in Methods {
		let Words = Method_Words(Method, Strips, Suffixes);

		let mut Best: Option<(usize, &String)> = None;

		for Variant in Variants {
			let Variant_Words = Variant_Words(Variant);

			if Variant_Words.is_empty() {
				continue;
			}

			if Words_Match(&Variant_Words, &Words) {
				let Score = Variant_Words.len() * 100 + Variant.len();

				if Best.map(|(Each, _)| Score > Each).unwrap_or(true) {
					Best = Some((Score, Variant));
				}
			}
		}

		if let Some((_, Variant)) = Best {
			if Seen.insert((Variant.clone(), Method.clone())) {
				Out.entry(Variant.clone()).or_default().push(Method.clone());
			}
		}
	}

	Out
}

/// Split a CamelCase identifier into lowercase words.
fn Split_Words(Text: &str) -> Vec<String> {
	let mut Words: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Previous_Lower = false;

	for Character in Text.chars() {
		if Character == '$' || Character == '_' || Character == '-' {
			if !Current.is_empty() {
				Words.push(Current.to_ascii_lowercase());

				Current.clear();
			}

			Previous_Lower = false;

			continue;
		}

		if Character.is_ascii_uppercase()
			&& Previous_Lower
			&& !Current.is_empty()
		{
			Words.push(Current.to_ascii_lowercase());

			Current.clear();
		}

		Previous_Lower =
			Character.is_ascii_lowercase() || Character.is_ascii_digit();

		Current.push(Character);
	}

	if !Current.is_empty() {
		Words.push(Current.to_ascii_lowercase());
	}

	Words
}

fn Variant_Words(Variant: &str) -> Vec<String> { Split_Words(Variant) }

fn Method_Words(
	Method: &str,

	Strips: &[&str],

	Suffixes: &[&str],
) -> Vec<String> {
	let mut Words = Split_Words(Method);

	if let Some(First) = Words.first().cloned() {
		if Strips.contains(&First.as_str()) {
			Words.remove(0);
		}
	}

	if let Some(Last) = Words.last().cloned() {
		if Suffixes.contains(&Last.as_str()) {
			Words.pop();
		}
	}

	Words
}

fn Word_Matches(Left: &str, Right: &str) -> bool {
	Left == Right
		|| Left == format!("{Right}s")
		|| Left == format!("{Right}es")
		|| Right == format!("{Left}s")
		|| Right == format!("{Left}es")
}

fn Words_Match(Variant: &[String], Method: &[String]) -> bool {
	if Method.is_empty() {
		return false;
	}

	let Missing_Document = Variant.len() > 1
		&& Variant.iter().any(|Each| Each == "document")
		&& !Method.iter().any(|Each| Each == "document");

	Variant.iter().all(|Word| {
		if Missing_Document && Word == "document" {
			return true;
		}

		Method.iter().any(|Each| Word_Matches(Word, Each))
	})
}

/// Build one base descriptor row for a surface member.
fn Base(
	Surface_Kind: Kind::Enum,

	Pattern_Value: Pattern::Enum,

	Shape: &str,

	Member: &str,

	Provenance: &str,
) -> Common::Surface::Descriptor::Struct {
	let Codec = match Pattern_Value {
		Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => "None",

		_ => "Hosted::Boundary",
	};

	Common::Surface::Descriptor::Struct {
		ID: Validate::Key(Surface_Kind, Shape, Member),

		Kind: Surface_Kind,

		Pattern: Pattern_Value,

		Shape: Shape.to_string(),

		Member: Member.to_string(),

		TypeSignature: String::new(),

		Direction: "Bidirectional".to_string(),

		Request: String::new(),

		Response: String::new(),

		Event: "None".to_string(),

		Stream: "None".to_string(),

		Handle: "None".to_string(),

		Key: "string".to_string(),

		Codec: Codec.to_string(),

		Owner: "StockRenderer".to_string(),

		ReplyPolicy: match Pattern_Value {
			Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => "None",

			_ => "Reply",
		}
		.to_string(),

		EffectPolicy: "None".to_string(),

		Guard: "OwnerGate".to_string(),

		SessionScope: "Session".to_string(),

		Capability: String::new(),

		Tier: "Stock".to_string(),

		Provenance: Provenance.to_string(),

		Certificate: "Land.SurfaceDescriptor/1".to_string(),

		Tests: String::new(),

		Family: String::new(),

		Source: String::new(),

		State: State::Lifecycle::Enum::Described,

		Implementation: State::Implementation::Enum::Bridge,

		Verification: State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: "DefaultProvider".to_string(),

		RowState: "Descriptor".to_string(),
	}
}

/// Build one canonical `ExtensionAPI` / `VSCodeAPI` SurfaceDescriptor row for
/// one declared API endpoint. Routing classification (signature, plane,
/// mechanism) is owned by the typed `VSCodeAPI` projection; this row owns the
/// canonical endpoint identity.
fn VSCodeAPI_Row(
	Shape: &str,

	Member: &str,

	Name: &str,

	Source: &str,

	Provenance: &str,
) -> Common::Surface::Descriptor::Struct {
	let mut Out = Base(
		Kind::Enum::ExtensionAPI,
		Pattern::Enum::Callback,
		Shape,
		Member,
		Provenance,
	);

	Out.TypeSignature = format!("vscode.{Shape}.{Name}");

	Out.Direction = "ClientToHost".to_string();

	Out.Codec = "Contract::CrossLanguage".to_string();

	Out.Owner = "Node".to_string();

	Out.ReplyPolicy = "Reply".to_string();

	Out.EffectPolicy = "None".to_string();

	Out.Guard = "OwnerGate".to_string();

	Out.SessionScope = "Session".to_string();

	Out.Capability = "TierExtensionAPI".to_string();

	Out.Tier = "Node".to_string();

	Out.Family = "VSCodeAPI".to_string();

	Out.Source = Source.to_string();

	Out.Tests = "Element/Maintain/Test/Codegen/TransportManifest".to_string();

	Out.State = State::Lifecycle::Enum::Described;

	Out.Implementation = State::Implementation::Enum::Stock;

	Out.Verification = State::Verification::Enum::Static;

	Out.Weight = 1;

	Out
}

/// Split a source row id at its last `/` into shape and member.
fn Split_ID(ID: &str) -> (String, String) {
	match ID.rsplit_once('/') {
		Some((Head, Tail)) => (Head.to_string(), Tail.to_string()),

		None => ("Root".to_string(), ID.to_string()),
	}
}

/// The leading `/` segment of a source row id.
fn Shape_Prefix(ID: &str) -> &str {
	ID.split('/').next().unwrap_or("Transport")
}

/// Map a manifest entry prefix and kind to the surface kind and pattern.
fn Entry_Kind(
	ID: &str,

	Manifest_Kind: Common::Transport::Manifest::Entry::Kind,
) -> (Kind::Enum, Pattern::Enum) {
	let PatternValue = match Manifest_Kind {
		Common::Transport::Manifest::Entry::Kind::Request
		| Common::Transport::Manifest::Entry::Kind::ChannelCall => {
			Pattern::Enum::RequestResponse
		},

		Common::Transport::Manifest::Entry::Kind::Notification => {
			Pattern::Enum::Notification
		},

		Common::Transport::Manifest::Entry::Kind::Event
		| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
			Pattern::Enum::Event
		},
	};

	if ID.starts_with("IPC/") {
		let PatternCommand = match Manifest_Kind {
			Common::Transport::Manifest::Entry::Kind::ChannelCall => {
				Pattern::Enum::Command
			},

			_ => PatternValue,
		};

		return (Kind::Enum::HostBoundaryIPC, PatternCommand);
	}

	if ID.starts_with("Handler/") {
		return (Kind::Enum::WorkbenchService, PatternValue);
	}

	if ID.starts_with("SkyEvent/") {
		return (Kind::Enum::Effect, Pattern::Enum::Event);
	}

	if ID.starts_with("Reverse/") {
		let ReversePattern = match Manifest_Kind {
			Common::Transport::Manifest::Entry::Kind::Event
			| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
				Pattern::Enum::Notification
			},

			_ => PatternValue,
		};

		return (Kind::Enum::ExternalProtocol, ReversePattern);
	}

	if ID.starts_with("Protocol/Dispatch/") {
		return (Kind::Enum::MainThreadProtocol, PatternValue);
	}

	(Kind::Enum::HostBoundaryIPC, PatternValue)
}

/// The response class of a manifest kind.
fn Reply_Class(Kind: Common::Transport::Manifest::Entry::Kind) -> &'static str {
	match Kind {
		Common::Transport::Manifest::Entry::Kind::Request
		| Common::Transport::Manifest::Entry::Kind::ChannelCall => "Reply",

		_ => "None",
	}
}

/// The codec identity of one transport wire.
fn Codec_Of_Wire(
	Wire: Common::Transport::Manifest::Entry::Wire,
) -> &'static str {
	match Wire {
		Common::Transport::Manifest::Entry::Wire::gRPCNative
		| Common::Transport::Manifest::Entry::Wire::gRPCWeb => {
			"Contract::CrossLanguage"
		},

		_ => "Hosted::Boundary",
	}
}

/// The capability label of one surface kind.
fn Capability_Of_Kind(Surface_Kind: Kind::Enum) -> &'static str {
	match Surface_Kind {
		Kind::Enum::MainThreadProtocol => "TierMainThread",

		Kind::Enum::HostBoundaryIPC => "TierIPC",

		Kind::Enum::WorkbenchService => "TierWorkbench",

		Kind::Enum::Effect => "TierEffect",

		Kind::Enum::ExternalProtocol => "TierExternal",

		_ => "",
	}
}

/// The build tier of one surface kind.
fn Tier_Of_Kind(Surface_Kind: Kind::Enum) -> &'static str {
	match Surface_Kind {
		Kind::Enum::MainThreadProtocol => "Stock",

		Kind::Enum::ExtensionAPI => "Node",

		_ => "Mountain",
	}
}

/// Whether a derived row has a non-empty text column.
fn Cell_Text(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> bool {
	!Cell_Text_Value(Row, Name).is_empty()
}

/// Read one text column of a derived row, or the empty string.
fn Cell_Text_Value(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> String {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Text.clone()
				},

				_ => String::new(),
			}
		},

		None => String::new(),
	}
}

/// Read one flag column of a derived row.
fn Cell_Flag(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> bool {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Flag(Flag) => *Flag,

				_ => false,
			}
		},

		None => false,
	}
}

/// Read one text-list column of a derived row.
fn Cell_List(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Vec<String> {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::TextList(Items) => {
					Items.clone()
				},

				_ => Vec::new(),
			}
		},

		None => Vec::new(),
	}
}

/// Project descriptor rows to `Store::Derived::Kind::SurfaceDescriptor` rows
/// plus one `Summary` measurement row and the universal Graph edge rows
/// (`RowKind = "Edge"`) plus one `GraphSummary` row.
pub fn Derived_Rows(
	Rows: &[Common::Notice::SurfaceDescriptor],

	Measured: &Measurement::Struct,

	Source_Digest: &str,
) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Provenance = "Maintain.Codegen.Transport@SurfaceDescriptor/1";

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> =
		Vec::with_capacity(Rows.len() + 1);

	for Row in Rows {
		let Body = &Row.Body;

		let Values = vec![
			Text_Column("Capability", &Body.Capability),
			Text_Column("Certificate", &Body.Certificate),
			Text_Column("Codec", &Body.Codec),
			Text_Column("Direction", &Body.Direction),
			Text_Column("EffectPolicy", &Body.EffectPolicy),
			Text_Column("Event", &Body.Event),
			Text_Column("Family", &Body.Family),
			Text_Column("Guard", &Body.Guard),
			Text_Column("Handle", &Body.Handle),
			Text_Column("ID", &Row.NoticeID),
			Text_Column("Implementation", Body.Implementation.As_Str()),
			Text_Column("Key", &Body.Key),
			Text_Column("Kind", Body.Kind.As_Str()),
			Text_Column("Match", &Body.Match),
			Text_Column("Member", &Body.Member),
			Text_Column("Owner", &Body.Owner),
			Text_Column("Pattern", Body.Pattern.As_Str()),
			Text_Column("Provider", &Body.Provider),
			Text_Column("Provenance", &Body.Provenance),
			Text_Column("ReplyPolicy", &Body.ReplyPolicy),
			Text_Column("Request", &Body.Request),
			Text_Column("Response", &Body.Response),
			Text_Column("RowKind", "Descriptor"),
			Text_Column("RowState", &Body.RowState),
			Text_Column("SessionScope", &Body.SessionScope),
			Text_Column("Shape", &Body.Shape),
			Text_Column("Source", &Body.Source),
			Text_Column("State", Body.State.As_Str()),
			Text_Column("Stream", &Body.Stream),
			Text_Column("Tests", &Body.Tests),
			Text_Column("Tier", &Body.Tier),
			Text_Column("Tile", &Body.Tile),
			Text_Column("TypeSignature", &Body.TypeSignature),
			Text_Column("Verification", Body.Verification.As_Str()),
			Unsigned_Column("Weight", u64::from(Body.Weight)),
		];

		Out.push(Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::Container,
			Key: Row.NoticeID.clone(),
			Values,
			Provenance: Provenance.to_string(),
			Source_Digest: Source_Digest.to_string(),
		});
	}

	Out.push(Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::Container,
		Key: String::from("Summary"),
		Values: vec![
			Unsigned_Column("Disabled", Measured.Disabled.Value()),
			Unsigned_Column("MissingOrStub", Measured.Missing_Or_Stub as u64),
			Text_Column("RowKind", "Summary"),
			Text_Column(
				"SupportScore",
				&format!("{:.2}", Measured.Support_Score.Value()),
			),
			Unsigned_Column("Total", Measured.Total as u64),
			Unsigned_Column("Weight", Measured.Weight.Value()),
		],
		Provenance: Provenance.to_string(),
		Source_Digest: Source_Digest.to_string(),
	});

	let Edges = super::SurfaceGraph::Edges(Rows)?;

	Out.extend(super::SurfaceGraph::Derived_Rows(&Edges, Source_Digest));

	Ok(Out)
}

fn Text_Column(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned_Column(
	Name: &str,

	Value: u64,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
	}
}

const COLUMN_NAMES: &[&str] = &[
	"ID",
	"Kind",
	"Pattern",
	"Shape",
	"Member",
	"TypeSignature",
	"Direction",
	"Request",
	"Response",
	"Event",
	"Stream",
	"Handle",
	"Key",
	"Codec",
	"Owner",
	"ReplyPolicy",
	"EffectPolicy",
	"Guard",
	"SessionScope",
	"Capability",
	"Tier",
	"Provenance",
	"Certificate",
	"Tests",
	"Family",
	"Source",
	"State",
	"Implementation",
	"Verification",
	"Tile",
	"Match",
	"Provider",
	"RowState",
];

fn Field<'a>(
	Row: &'a Common::Notice::SurfaceDescriptor,

	Name: &str,
) -> &'a str {
	let Body = &Row.Body;

	match Name {
		"ID" => &Row.NoticeID,

		"Kind" => Body.Kind.As_Str(),

		"Pattern" => Body.Pattern.As_Str(),

		"Shape" => &Body.Shape,

		"Member" => &Body.Member,

		"TypeSignature" => &Body.TypeSignature,

		"Direction" => &Body.Direction,

		"Request" => &Body.Request,

		"Response" => &Body.Response,

		"Event" => &Body.Event,

		"Stream" => &Body.Stream,

		"Handle" => &Body.Handle,

		"Key" => &Body.Key,

		"Codec" => &Body.Codec,

		"Owner" => &Body.Owner,

		"ReplyPolicy" => &Body.ReplyPolicy,

		"EffectPolicy" => &Body.EffectPolicy,

		"Guard" => &Body.Guard,

		"SessionScope" => &Body.SessionScope,

		"Capability" => &Body.Capability,

		"Tier" => &Body.Tier,

		"Provenance" => &Body.Provenance,

		"Certificate" => &Body.Certificate,

		"Tests" => &Body.Tests,

		"Family" => &Body.Family,

		"Source" => &Body.Source,

		"State" => Body.State.As_Str(),

		"Implementation" => Body.Implementation.As_Str(),

		"Verification" => Body.Verification.As_Str(),

		"Tile" => &Body.Tile,

		"Match" => &Body.Match,

		"Provider" => &Body.Provider,

		"RowState" => &Body.RowState,

		_ => "",
	}
}

fn Column_Identifier(Name: &str) -> String { Name.to_uppercase() }

/// Render the typed Rust SurfaceDescriptor projection.
pub fn RenderRust(
	Rows: &[Common::Notice::SurfaceDescriptor],
) -> Result<String, String> {
	let mut Pool = Generator::Projection::Pool::New();

	let mut Columns: Vec<Vec<u16>> = Vec::new();

	for Name in COLUMN_NAMES {
		Columns.push(
			Pool.Column(Rows.iter().map(|Row| Field(Row, Name).to_string())),
		);
	}

	let mut Out = String::new();

	Out.push_str("// Generated by Maintain Codegen Transport; do not edit.\n");

	Out.push_str("// Canonical SurfaceDescriptor projection (Common::Notice::SurfaceDescriptor = Container<SurfaceKind>).\n\n");

	Out.push_str(&format!("/// Number of generated SurfaceDescriptor rows.\npub const ROW_COUNT:usize = {}usize;\n\n", Rows.len()));

	Out.push_str(&Pool.Render_Const_Pool());

	for (Position, Name) in COLUMN_NAMES.iter().enumerate() {
		Out.push_str(&Generator::Projection::Pool::Render_Const_Column(
			Name,
			&Columns[Position],
		));
	}

	Out.push_str("const WEIGHT:&[u32] = &[\n\t");

	for Row in Rows {
		Out.push_str(&format!("{},", Row.Body.Weight));
	}

	Out.push_str("\n];\n\n");

	Out.push_str("fn Text(Index:u16) -> String { STRINGS[usize::from(Index)].to_string() }\n\n");

	Out.push_str("/// Every generated SurfaceDescriptor row (canonical Container<SurfaceKind>).\npub fn Rows() -> Vec<Common::Notice::SurfaceDescriptor> {\n\tlet mut Out:Vec<Common::Notice::SurfaceDescriptor> = Vec::with_capacity(ROW_COUNT);\n\tfor Index in 0..ROW_COUNT {\n\t\tlet Body = Common::Surface::Descriptor::Struct {\n");

	for Name in COLUMN_NAMES {
		let Identifier = Column_Identifier(Name);

		let Value = match *Name {
			"Kind" => {
				format!(
					"Common::Surface::Kind::Enum::From_Str(&Text({Identifier}[Index])).unwrap_or(Common::Surface::Kind::Enum::WorkbenchService)"
				)
			},

			"Pattern" => {
				format!(
					"Common::Surface::Pattern::Enum::From_Str(&Text({Identifier}[Index])).unwrap_or(Common::Surface::Pattern::Enum::LocalOnly)"
				)
			},

			"State" => {
				format!(
					"Common::Surface::State::Lifecycle::Enum::From_Str(&Text({Identifier}[Index])).unwrap_or(Common::Surface::State::Lifecycle::Enum::Declared)"
				)
			},

			"Implementation" => {
				format!(
					"Common::Surface::State::Implementation::Enum::From_Str(&Text({Identifier}[Index])).unwrap_or(Common::Surface::State::Implementation::Enum::Missing)"
				)
			},

			"Verification" => {
				format!(
					"Common::Surface::State::Verification::Enum::From_Str(&Text({Identifier}[Index])).unwrap_or(Common::Surface::State::Verification::Enum::None)"
				)
			},

			_ => format!("Text({Identifier}[Index])"),
		};

		Out.push_str(&format!("\t\t\t{Name}:{Value},\n"));
	}

	Out.push_str("\t\t\tWeight:WEIGHT[Index],\n\t\t};\n\t\tOut.push(Common::Notice::SurfaceDescriptor::From_Body(Body.ID.clone(), Body));\n\t}\n\tOut\n}\n\n");

	Out.push_str("/// Descriptor bodies of the generated rows.\npub fn Bodies() -> Vec<Common::Surface::Descriptor::Struct> { Rows().into_iter().map(|Row| Row.Body).collect() }\n\n");

	Out.push_str("/// Measurement over the generated rows.\npub fn Measurement() -> Common::Surface::Measurement::Struct { Common::Surface::Measurement::Struct::Count(&Bodies()) }\n\n");

	Out.push_str("/// Every generated row of one surface kind.\npub fn By_Kind(Kind:Common::Surface::Kind::Enum) -> Vec<Common::Notice::SurfaceDescriptor> { Rows().into_iter().filter(|Row| Row.Body.Kind == Kind).collect() }\n\n");

	Out.push_str("/// Every generated row of one measurement family.\npub fn By_Family(Family:&str) -> Vec<Common::Notice::SurfaceDescriptor> { Rows().into_iter().filter(|Row| Row.Body.Family == Family).collect() }\n\n");

	Out.push_str("/// Canonical row alias: one generated SurfaceDescriptor is a Container<SurfaceKind> / Row<SurfaceKind>.\npub type GeneratedSurfaceRow = Common::Notice::SurfaceDescriptor;\n\n");

	Out.push_str("/// Canonical container alias: Container<SurfaceKind> = Row<SurfaceKind> = Notice<SurfaceKind>.\npub type GeneratedSurfaceContainer = Common::Notice::Container<Common::Notice::SurfaceKind>;\n\n");

	Out.push_str("/// Every generated SurfaceDescriptor row through the canonical Surface_Rows name.\npub fn Surface_Rows() -> Vec<Common::Notice::SurfaceDescriptor> { Rows() }\n\n");

	Out.push_str("/// Generated SurfaceDescriptor row count.\npub fn Surface_Row_Count() -> usize { ROW_COUNT }\n\n");

	let Edges = super::SurfaceGraph::Edges(Rows)?;

	Out.push_str(&super::SurfaceGraph::RenderRust(&Edges));

	Out.push_str("// Notice aliases: every generated row/edge is a Container/Notice/Link/Channel alias.\npub use Common::Notice::{Container, Edge, Link, Notice, Row, SurfaceDescriptor, SurfaceKind};\npub type NoticeSurfaceDescriptor = Common::Notice::SurfaceDescriptor;\npub type NoticeSurfaceRow = Common::Notice::SurfaceDescriptor;\npub type NoticeSurfaceContainer = Common::Notice::Container<Common::Notice::SurfaceKind>;\npub type NoticeChannel = Common::Notice::NoticeChannel;\npub type NoticeChannelNotice = Common::Notice::ChannelNotice;\npub use Common::Notice::{Channel, ChannelKind, ChannelID, ChannelKey, ChannelSubject, Route, Table, Dispatch, Policy, Filter, Subscriber, Direction, Scope, Correlation, Sequence, Retention, Backpressure, Ack, Reply, Wire, Codec, Event, Message};\n");

	Ok(Out)
}

/// Decode the generated `NATIVE_HOST_METHODS` table from `HandlerRegistry.rs`
/// into `(wire, method, class, detail)` rows.
fn Native_Host_Method_Map(
	LandRoot: &Path,
) -> Vec<(String, String, String, String)> {
	let mut Out: Vec<(String, String, String, String)> = Vec::new();

	let Path = LandRoot.join(
		"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Out;
	};

	let Ok(File) = syn::parse_file(&Text) else {
		return Out;
	};

	let mut Strings: Vec<String> = Vec::new();

	let mut Wires: Vec<u16> = Vec::new();

	let mut Methods: Vec<u16> = Vec::new();

	let mut Classes: Vec<u16> = Vec::new();

	let mut Details: Vec<u16> = Vec::new();

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		let Name = Constant.ident.to_string();

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			continue;
		};

		match Name.as_str() {
			"NATIVE_HOST_STRINGS" => {
				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Str(Value) = &Literal.lit {
							Strings.push(Value.value());
						}
					}
				}
			},

			"NATIVE_HOST_WIRE" | "NATIVE_HOST_METHOD" | "NATIVE_HOST_CLASS"
			| "NATIVE_HOST_DETAIL" => {
				let mut Values: Vec<u16> = Vec::new();

				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Int(Value) = &Literal.lit {
							if let Ok(Index) = Value.base10_parse::<u16>() {
								Values.push(Index);
							}
						}
					}
				}

				match Name.as_str() {
					"NATIVE_HOST_WIRE" => Wires = Values,

					"NATIVE_HOST_METHOD" => Methods = Values,

					"NATIVE_HOST_CLASS" => Classes = Values,

					_ => Details = Values,
				}
			},

			_ => {},
		}
	}

	let Read = |Column: &Vec<u16>, Index: usize| -> String {
		Column
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default()
	};

	for Index in 0..Wires.len() {
		Out.push((
			Read(&Wires, Index),
			Read(&Methods, Index),
			Read(&Classes, Index),
			Read(&Details, Index),
		));
	}

	Out
}

/// Decode the generated `WIRE_OWNERS` table from `HandlerRegistry.rs` into
/// `wire -> (class, detail)`.
fn Wire_Owner_Map(
	LandRoot: &Path,
) -> std::collections::BTreeMap<String, (String, String)> {
	let mut Out: std::collections::BTreeMap<String, (String, String)> =
		std::collections::BTreeMap::new();

	let Path = LandRoot.join(
		"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Out;
	};

	let Ok(File) = syn::parse_file(&Text) else {
		return Out;
	};

	let mut Strings: Vec<String> = Vec::new();

	let mut Wires: Vec<u16> = Vec::new();

	let mut Classes: Vec<u16> = Vec::new();

	let mut Details: Vec<u16> = Vec::new();

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		let Name = Constant.ident.to_string();

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			continue;
		};

		match Name.as_str() {
			"WIRE_OWNER_STRINGS" => {
				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Str(Value) = &Literal.lit {
							Strings.push(Value.value());
						}
					}
				}
			},

			"WIRE_OWNER_WIRE" | "WIRE_OWNER_CLASS" | "WIRE_OWNER_DETAIL" => {
				let mut Values: Vec<u16> = Vec::new();

				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Int(Value) = &Literal.lit {
							if let Ok(Index) = Value.base10_parse::<u16>() {
								Values.push(Index);
							}
						}
					}
				}

				match Name.as_str() {
					"WIRE_OWNER_WIRE" => Wires = Values,

					"WIRE_OWNER_CLASS" => Classes = Values,

					_ => Details = Values,
				}
			},

			_ => {},
		}
	}

	for Index in 0..Wires.len() {
		let Some(Wire) = Strings.get(Wires[Index] as usize) else {
			continue;
		};

		let Class = Classes
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default();

		let Detail = Details
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default();

		Out.insert(Wire.clone(), (Class, Detail));
	}

	Out
}

/// Render the typed TypeScript SurfaceDescriptor projection.
pub fn RenderTs(
	Rows: &[Common::Notice::SurfaceDescriptor],
) -> Result<String, String> {
	let mut Out = String::new();

	Out.push_str("// Generated by Maintain Codegen Transport; do not edit.\n");

	Out.push_str("// Canonical SurfaceDescriptor projection: Container<SurfaceKind> (NoticeID + Body).\n\n");

	Out.push_str("import { CreateContainer, type Container, type ContainerSlots, type Kind, type NoFacets, type NoticeID } from '@codeeditorland/common/Target/Function/Container.js';\n\n");

	Out.push_str("export interface SurfaceDescriptorBody {\n");

	for Name in COLUMN_NAMES {
		Out.push_str(&format!("\treadonly {Name}: string;\n"));
	}

	Out.push_str("\treadonly Weight: number;\n}\n\n");

	Out.push_str("export interface SurfaceKind extends Kind {\n\treadonly Body: SurfaceDescriptorBody;\n\treadonly Name: 'SurfaceDescriptor';\n\treadonly Facets: NoFacets;\n}\n\n");

	Out.push_str("export type SurfaceDescriptor = Container<SurfaceKind>;\n\n");

	Out.push_str("export const CreateSurfaceDescriptor = (NoticeID: NoticeID, Body: SurfaceDescriptorBody, Slots: ContainerSlots<SurfaceKind> = {}): SurfaceDescriptor => CreateContainer<SurfaceKind>(NoticeID, Body, Slots);\n\n");

	Out.push_str(
		"export const SurfaceDescriptorRows: readonly SurfaceDescriptor[] = [\n",
	);

	for Row in Rows {
		Out.push_str("\tCreateSurfaceDescriptor(\n\t\t");

		Out.push_str(&TS_String(&Row.NoticeID));

		Out.push_str(",\n\t\t{\n");

		for Name in COLUMN_NAMES {
			Out.push_str(&format!(
				"\t\t\t{Name}: {},\n",
				TS_String(Field(Row, Name))
			));
		}

		Out.push_str(&format!(
			"\t\t\tWeight: {},\n\t\t}},\n\t),\n",
			Row.Body.Weight
		));
	}

	Out.push_str("];\n\n");

	Out.push_str(&format!(
		"export const SurfaceDescriptorCount = {};\n",
		Rows.len()
	));

	let Edges = super::SurfaceGraph::Edges(Rows)?;

	Out.push_str(&super::SurfaceGraph::RenderTs(&Edges));

	Ok(Out)
}

use Generator::Projection::TS_String;
