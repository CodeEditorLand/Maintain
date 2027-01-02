//! # KnowledgeDCE::Decide: evaluate every profile and profile x overlay variant
//!
//! ## Contract
//!
//! - `DecideProfiles(Graph, Values) -> Decisions`: evaluate every generated
//!   profile and every profile x tier-changing overlay: resolved tiers, define
//!   literals, prefix -> tier dispatch, node/websocket prefixes, dead branches,
//!   reachable sides and host/embedded derivation.
//! - `ResolveSharedDefines`: resolve the shared `Build::Define::Table`
//!   vocabulary for one environment, mirroring `Build::Define::Resolve`.
//! - `ResolveHostOf`: the host/embedded adapter, mirroring
//!   `Build::Resolution::Host::Resolve`.
//! - `ReachableSidesOf`: the browser/node sides a descriptor can reach.
//!
//! ## Limits
//!
//! - Pure over `Graph` and `Values`; writes nothing and reads no file.
//! - Overlay deltas are applied on top of the resolved profile tiers; a variant
//!   keeps the full decision for the digest view and the plan emits only its
//!   delta.

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use ::Generator::KnowledgeDCE::{
	Contract::HostTiers,
	JSON::{Canonical, Compact, Literal, Nullable, Object, StrMap, Strings},
};

use super::{
	Graph::Graph,
	Values::{DefineRow, Descriptor, Overlay, Values},
};

/// One dead branch with its stable id and human-readable reason.
#[derive(Clone, Debug)]
pub struct DeadBranch {
	pub ID: String,

	pub Reason: String,
}

impl DeadBranch {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("ID", Value::String(self.ID.clone())),
			("Reason", Value::String(self.Reason.clone())),
		])
	}
}

/// One tier value outside its allowed union.
#[derive(Clone, Debug)]
pub struct InvalidTier {
	pub Capability: String,

	pub Value: String,

	pub Allowed: Vec<String>,
}

impl InvalidTier {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("Allowed", Strings(&self.Allowed)),
			("Capability", Value::String(self.Capability.clone())),
			("Value", Value::String(self.Value.clone())),
		])
	}
}

/// The resolved decision for one profile or one profile x overlay variant.
#[derive(Clone, Debug)]
pub struct Decision {
	pub Descriptor: Descriptor,

	pub Tiers: BBTreeMap<String, String>,

	pub TierExtras: Vec<String>,

	pub Host: String,

	pub EmbeddedAssets: bool,

	pub ProductFlavor: Option<String>,

	pub Defines: BBTreeMap<String, Option<String>>,

	pub DynamicDefines: Vec<String>,

	pub RouteDispatch: BBTreeMap<String, String>,

	pub FallbackPrefixes: Vec<String>,

	pub NodePrefixes: Vec<String>,

	pub WebSocketPrefixes: Vec<String>,

	pub ReachableSides: Vec<String>,

	pub DeadBranches: Vec<DeadBranch>,

	pub InvalidTiers: Vec<InvalidTier>,
}

/// One variant decision plus the profile and overlay it was derived from.
#[derive(Clone, Debug)]
pub struct VariantDecision {
	pub Decision: Decision,

	pub Profile: String,

	pub Overlay: String,
}

/// Every profile and variant decision.
#[derive(Clone, Debug)]
pub struct Decisions {
	pub Profiles: BBTreeMap<String, Decision>,

	pub Variants: BBTreeMap<String, VariantDecision>,

	pub OverlayNames: Vec<String>,
}

/// Render a defines map (`null` marks a dynamic define).
pub fn Defines_JSON(Defines: &BBTreeMap<String, Option<String>>) -> Value {
	Value::Object(
		Defines
			.iter()
			.map(|(Key, Entry)| {
				(
					Key.clone(),
					match Entry {
						Some(Each) => Value::String(Each.clone()),

						None => Value::Null,
					},
				)
			})
			.collect(),
	)
}

/// Render the dead branches array.
pub fn DeadBranches_JSON(Branches: &[DeadBranch]) -> Value {
	Value::Array(Branches.iter().map(DeadBranch::JSON).collect())
}

/// Render the invalid tiers array.
pub fn InvalidTiers_JSON(Invalid: &[InvalidTier]) -> Value {
	Value::Array(Invalid.iter().map(InvalidTier::JSON).collect())
}

impl Decision {
	/// The plan's profile entry, including the service prune candidates.
	pub fn Plan_JSON(&self, PruneCandidates: Value) -> Value {
		Object(vec![
			("Descriptor", self.Descriptor.Plan_JSON()),
			("Tiers", StrMap(&self.Tiers)),
			("TierExtras", Strings(&self.TierExtras)),
			("Host", Value::String(self.Host.clone())),
			("EmbeddedAssets", Value::Bool(self.EmbeddedAssets)),
			("ProductFlavor", Nullable(&self.ProductFlavor)),
			("Defines", Defines_JSON(&self.Defines)),
			("DynamicDefines", Strings(&self.DynamicDefines)),
			("RouteDispatch", StrMap(&self.RouteDispatch)),
			("FallbackPrefixes", Strings(&self.FallbackPrefixes)),
			("NodePrefixes", Strings(&self.NodePrefixes)),
			("WebSocketPrefixes", Strings(&self.WebSocketPrefixes)),
			("ReachableSides", Strings(&self.ReachableSides)),
			("DeadBranches", DeadBranches_JSON(&self.DeadBranches)),
			("InvalidTiers", InvalidTiers_JSON(&self.InvalidTiers)),
			("PruneCandidates", PruneCandidates),
		])
	}

	/// The decide-stage view of a profile decision (the decisions digest
	/// input).
	pub fn Profile_View_JSON(&self) -> Value {
		Object(vec![
			("Tiers", StrMap(&self.Tiers)),
			("Defines", Defines_JSON(&self.Defines)),
			("DynamicDefines", Strings(&self.DynamicDefines)),
			("RouteDispatch", StrMap(&self.RouteDispatch)),
			("DeadBranches", DeadBranches_JSON(&self.DeadBranches)),
			("ReachableSides", Strings(&self.ReachableSides)),
		])
	}

	/// The decide-stage view of a variant decision (the decisions digest
	/// input).
	pub fn Variant_View_JSON(&self) -> Value {
		Object(vec![
			("Tiers", StrMap(&self.Tiers)),
			("Defines", Defines_JSON(&self.Defines)),
			("DynamicDefines", Strings(&self.DynamicDefines)),
			("RouteDispatch", StrMap(&self.RouteDispatch)),
			("DeadBranches", DeadBranches_JSON(&self.DeadBranches)),
		])
	}
}

impl Decisions {
	/// The decide-stage digest view: every profile and variant decision.
	pub fn View_JSON(&self) -> Value {
		let Profiles: Value = Value::Object(
			self.Profiles
				.iter()
				.map(|(Name, Decision)| {
					(Name.clone(), Decision.Profile_View_JSON())
				})
				.collect(),
		);

		let Variants: Value = Value::Object(
			self.Variants
				.iter()
				.map(|(Name, Variant)| {
					(Name.clone(), Variant.Decision.Variant_View_JSON())
				})
				.collect(),
		);

		Object(vec![
			("Profiles", Profiles),
			("Variants", Variants),
			("OverlayNames", Strings(&self.OverlayNames)),
		])
	}

	/// SHA-256 of the canonical decide-stage view.
	pub fn Digest(&self) -> String {
		::Generator::KnowledgeDCE::JSON::SHA256(&Canonical(&self.View_JSON()))
	}
}

/// Resolve the shared define vocabulary for one environment (mirrors
/// `Build::Define::Resolve`).
///
/// Returns the define map (`None` for a non-production `__INCREMENT__`) and the
/// dynamic define names.
pub fn ResolveSharedDefines(
	Env: &BBTreeMap<String, String>,

	Table: &[DefineRow],
) -> (BBTreeMap<String, Option<String>>, Vec<String>) {
	let DevFlag = || -> bool {
		let Explicit = Env.get("__DEV__").map(|Each| Each.trim());

		if Explicit == Some("true") {
			return true;
		}

		if Explicit == Some("false") {
			return false;
		}

		Env.get(Hosted::Environment::Typed::NODE_ENV).map(String::as_str)
			!= Some(crate::Configuration::Profile::CLI::Merge::Flags::Node_Environment_Production)
			|| Env.get("TAURI_ENV_DEBUG").map(String::as_str) == Some("true")
	};

	let mut Out: BBTreeMap<String, Option<String>> = BBTreeMap::new();

	let mut Dynamic: Vec<String> = Vec::new();

	for Row in Table {
		match Row.Kind.as_str() {
			"Dev" => {
				if Row.Define == "__TRACK_DISPOSABLES__" {
					Out.insert(
						Row.Define.clone(),
						Some(
							match Env
								.get("__TRACK_DISPOSABLES__")
								.map(|Each| Each.trim())
							{
								Some("true") => "true".to_string(),

								Some("false") => "false".to_string(),

								_ => DevFlag().to_string(),
							},
						),
					);
				} else {
					Out.insert(Row.Define.clone(), Some(DevFlag().to_string()));
				}
			},

			"Build" => {
				let Explicit = Env.get("__INCREMENT__").map(|Each| Each.trim());

				let Production = Env
					.get(Hosted::Environment::Typed::NODE_ENV)
					.map(String::as_str)
					== Some(
						crate::Configuration::Profile::CLI::Merge::Flags::Node_Environment_Production,
					);

				let Supplied = Env.get("Increment").map(|Each| Each.trim());

				if let Some(Explicit) = Explicit.filter(|Each| !Each.is_empty())
				{
					Out.insert(Row.Define.clone(), Some(Literal(Explicit)));
				} else if let Some(Supplied) =
					Supplied.filter(|Each| !Each.is_empty())
				{
					Out.insert(
						Row.Define.clone(),
						Some(Literal(&format!(
							"{}-{Supplied}",
							match Production {
								true => "PRODUCTION",

								false => "DEVELOPMENT",
							}
						))),
					);
				} else if Production {
					Out.insert(
						Row.Define.clone(),
						Some(Literal("PRODUCTION-Unversioned")),
					);
				} else {
					Out.insert(Row.Define.clone(), None);

					Dynamic.push(Row.Define.clone());
				}
			},

			"Env" => {
				let Value = Env
					.get(&Row.Env)
					.cloned()
					.unwrap_or_else(|| Row.Default.clone());

				Out.insert(Row.Define.clone(), Some(Literal(&Value)));
			},

			_ => {},
		}
	}

	(Out, Dynamic)
}

/// Reachable service sides for one profile descriptor.
pub fn ReachableSidesOf(Descriptor: &Descriptor) -> Vec<String> {
	let mut Sides: Vec<String> = Vec::new();

	let Browser = Descriptor.Workbench != "None";

	let Node = ["CocoonNode", "ServerNode"]
		.contains(&Descriptor.ExtensionHost.as_str())
		|| Descriptor.Shell == "Node"
		|| ["Server", "RemoteWeb"].contains(&Descriptor.Workbench.as_str());

	if Browser {
		Sides.push("browser".to_string());
	}

	if Node {
		Sides.push("node".to_string());
	}

	Sides
}

/// Resolved host adapter for one profile, mirroring
/// `Build::Resolution::Host::Resolve`.
///
/// `Host` keeps the three-way distinction (`Tauri-Server` serves a URL;
/// `Tauri` serves the frontend from `FileSystem`; `Tauri-Embed` serves the
/// embedded asset map), while `EmbeddedAssets` is the actual embedding
/// semantics of `Store::Interface::Host`: both `Tauri` and `Tauri-Embed`
/// resolve `frontendDist` to the local `../Sky/Target` tree, so the frontend is
/// embedded for every host except `Tauri-Server`.
pub fn ResolveHostOf(
	Descriptor: &Descriptor,

	Env: &BBTreeMap<String, String>,

	Tiers: &BBTreeMap<String, String>,
) -> (String, bool) {
	let Preset = Env
		.get("LandPreset")
		.cloned()
		.unwrap_or_else(|| Descriptor.Preset.clone());

	// `Remote` (`Workbench=RemoteWeb`, `ExtensionHost=ServerNode`,
	// `Transport=ServerWS`) is served by the Rest Node server that Mountain's
	// `RemoteWeb` window launches from `serve.js` when `LandRemoteURL` is
	// unset, so it takes the URL-loading `Tauri-Server` host and its resource
	// map even though its Rest compile product stays `Static`. Every other
	// non-Server product keeps the embedded/disk Tauri host.
	let Product = Env
		.get("Product")
		.cloned()
		.unwrap_or_else(|| Descriptor.Product.clone());

	let Scheme_Assets = Tiers
		.get("SchemeAssets")
		.cloned()
		.unwrap_or_else(|| String::from("Embedded"));

	Common::Domain::Route::Host::Resolve(&Product, &Preset, &Scheme_Assets)
}

/// Decide one profile (optionally under one flavor overlay's tier delta).
pub fn DecideOne(
	Descriptor: &Descriptor,

	Env: &BBTreeMap<String, String>,

	Overlay: Option<&Overlay>,

	Values: &Values,
) -> Decision {
	let mut Tiers: BBTreeMap<String, String> = BBTreeMap::new();

	let mut InvalidTiers: Vec<InvalidTier> = Vec::new();

	let Known = &Values.TierRows;

	for (Capability, Row) in Known {
		let Raw = Env
			.get(&format!("Tier{Capability}"))
			.filter(|Each| !Each.is_empty());

		Tiers.insert(
			Capability.clone(),
			Raw.cloned().unwrap_or_else(|| Row.Default.clone()),
		);
	}

	Tiers.insert(
		"Shim".to_string(),
		Env.get("TierShim")
			.filter(|Each| !Each.is_empty())
			.cloned()
			.unwrap_or_else(|| "None".to_string()),
	);

	let mut TierExtras: Vec<String> = Vec::new();

	for (Key, Value) in Env {
		let Some(Rest) = Key.strip_prefix("Tier") else {
			continue;
		};

		if Rest.is_empty()
			|| !Rest.chars().all(|Each| Each.is_ascii_alphanumeric())
		{
			continue;
		}

		let Capability = Rest.to_string();

		if Known.contains_key(&Capability) || Capability == "Shim" {
			continue;
		}

		Tiers.insert(Capability.clone(), Value.clone());

		TierExtras.push(Capability);
	}

	if let Some(Overlay) = Overlay {
		for (Capability, Value) in &Overlay.Tiers {
			Tiers.insert(Capability.clone(), Value.clone());
		}
	}

	for (Capability, Value) in &Tiers {
		let Row = Known.get(Capability);

		if let Some(Allowed) = {
			let Eliminated: Option<&Vec<String>> = match Capability.as_str() {
				"Shim" => Some(&Values.ShimLevels),

				_ => Row.map(|Each| &Each.Allowed),
			};

			Eliminated
		} {
			if !Allowed.contains(Value) {
				InvalidTiers.push(InvalidTier {
					Capability: Capability.clone(),
					Value: Value.clone(),
					Allowed: Allowed.clone(),
				});
			}
		}
	}

	let mut RouteTier: BBTreeMap<String, String> = BBTreeMap::new();

	for (Prefix, Capability) in &Values.ChannelRouteTier {
		RouteTier.insert(
			Prefix.clone(),
			Tiers
				.get(Capability)
				.cloned()
				.unwrap_or_else(|| "Mountain".to_string()),
		);
	}

	let mut Dispatch = RouteTier.clone();

	for Prefix in &Values.MountainOwnedRoutes {
		Dispatch.insert(Prefix.clone(), "Mountain".to_string());
	}

	let RouteDispatch: BBTreeMap<String, String> = Dispatch;

	let FallbackPrefixes: Vec<String> = Values
		.ChannelPrefixes
		.iter()
		.filter(|Prefix| !RouteDispatch.contains_key(*Prefix))
		.cloned()
		.collect();

	let NodePrefixes: Vec<String> = RouteDispatch
		.iter()
		.filter(|(_, Value)| {
			Value.as_str() == "Node" || Value.as_str() == "NodeDeferred"
		})
		.map(|(Prefix, _)| Prefix.clone())
		.collect();

	let WebSocketPrefixes: Vec<String> = RouteDispatch
		.iter()
		.filter(|(_, Value)| Value.as_str() == "WebSocket")
		.map(|(Prefix, _)| Prefix.clone())
		.collect();

	let (Shared, DynamicDefines) =
		ResolveSharedDefines(Env, &Values.DefineTable);

	let mut Defines: BBTreeMap<String, Option<String>> = Shared;

	for Capability in Tiers.keys() {
		Defines.insert(
			format!("__LandTier_{Capability}__"),
			Some(Literal(
				Tiers.get(Capability).map(String::as_str).unwrap_or(""),
			)),
		);
	}

	for Capability in Tiers.keys() {
		Defines.insert(
			format!("import.meta.env.Tier{Capability}"),
			Some(Literal(
				Tiers.get(Capability).map(String::as_str).unwrap_or(""),
			)),
		);
	}

	Defines.insert(
		"__LAND_ROUTE_TIER__".to_string(),
		Some(Compact(&StrMap(&RouteTier))),
	);

	Defines.insert(
		"__LAND_ROUTE_DISPATCH__".to_string(),
		Some(Compact(&StrMap(&RouteDispatch))),
	);

	Defines.insert(
		"__LAND_ROUTE_PREFIXES__".to_string(),
		Some(Compact(&Strings(&Values.ChannelPrefixes))),
	);

	let IPC = Tiers.get("IPC").map(String::as_str);

	let mut DeadBranches: Vec<DeadBranch> = Vec::new();

	if Tiers.get("WebSocket").map(String::as_str) == Some("Disabled")
		&& WebSocketPrefixes.is_empty()
	{
		DeadBranches.push(DeadBranch {
			ID:"websocket:mist-unreachable".to_string(),

			Reason:"TierWebSocket=Disabled and no route prefix dispatches to WebSocket; the Mist WS transport is never selected.".to_string(),
		});
	}

	if Tiers.get("Shim").map(String::as_str) == Some("None") {
		DeadBranches.push(DeadBranch {
			ID:"shim:disabled".to_string(),

			Reason:"TierShim=None; Shim gate IsEnabled folds to false and the Shim modules are unreachable.".to_string(),
		});
	}

	if Tiers.get("ExtensionHost").map(String::as_str) == Some("Disabled") {
		DeadBranches.push(DeadBranch {
			ID:"extension-host:disabled".to_string(),

			Reason:"TierExtensionHost=Disabled; extension host process code is unreachable for this profile.".to_string(),
		});
	}

	if IPC == Some("Mountain") && NodePrefixes.is_empty() {
		DeadBranches.push(DeadBranch {
			ID:"ipc:node-fallback-unreachable".to_string(),

			Reason:"TierIPC=Mountain and no route prefix dispatches to Node/NodeDeferred; the Cocoon fallback path is unreachable.".to_string(),
		});
	}

	if IPC == Some("Node") && WebSocketPrefixes.is_empty() {
		DeadBranches.push(DeadBranch {
			ID:"ipc:mountain-first-unreachable".to_string(),

			Reason:"TierIPC=Node; every non-pinned prefix goes to Cocoon and only Mountain-owned pins reach Mountain.".to_string(),
		});
	}

	if (IPC == Some("Node") || IPC == Some("NodeDeferred"))
		&& !NodePrefixes.iter().any(|Prefix| Prefix == "__ipc__")
		&& RouteDispatch.values().all(|Value| Value.as_str() != "Node")
	{
		DeadBranches.push(DeadBranch {
			ID:"dispatch:no-node-prefix".to_string(),

			Reason:"No route prefix resolves to Node; only the global IPC fallback can reach the Node tier.".to_string(),
		});
	}

	let (Host, EmbeddedAssets) = ResolveHostOf(Descriptor, Env, &Tiers);

	let ProductFlavor = Overlay
		.and_then(|Each| Each.ProductFlavor.clone())
		.or_else(|| Env.get("ProductFlavor").cloned())
		.or_else(|| Some(Descriptor.Flavor.clone()));

	let ReachableSides = ReachableSidesOf(Descriptor);

	Decision {
		Descriptor: Descriptor.clone(),

		Tiers,

		TierExtras,

		Host,

		EmbeddedAssets,

		ProductFlavor,

		Defines,

		DynamicDefines,

		RouteDispatch,

		FallbackPrefixes,

		NodePrefixes,

		WebSocketPrefixes,

		ReachableSides,

		DeadBranches,

		InvalidTiers,
	}
}

/// Evaluate every generated profile and every profile x tier-changing overlay.
pub fn DecideProfiles(Graph: &Graph, Values: &Values) -> Decisions {
	let mut Profiles: BBTreeMap<String, Decision> = BBTreeMap::new();

	for Name in &Graph.ProfileNames {
		let Some(Descriptor) = Graph.Profiles.get(Name) else {
			continue;
		};

		let Empty: BBTreeMap<String, String> = BBTreeMap::new();

		let Env = Values.ProfileEnvs.get(Name).unwrap_or(&Empty);

		Profiles.insert(Name.clone(), DecideOne(Descriptor, Env, None, Values));
	}

	let mut Variants: BBTreeMap<String, VariantDecision> = BBTreeMap::new();

	for Name in &Graph.ProfileNames {
		let Some(Descriptor) = Graph.Profiles.get(Name) else {
			continue;
		};

		let Empty: BBTreeMap<String, String> = BBTreeMap::new();

		let Env = Values.ProfileEnvs.get(Name).unwrap_or(&Empty);

		for OverlayName in &Graph.TierChangingOverlays {
			let Some(Overlay) = Values.Overlays.get(OverlayName) else {
				continue;
			};

			let Decision = DecideOne(Descriptor, Env, Some(Overlay), Values);

			Variants.insert(
				format!("{Name}+{OverlayName}"),
				VariantDecision {
					Decision,
					Profile: Name.clone(),
					Overlay: OverlayName.clone(),
				},
			);
		}
	}

	Decisions {
		Profiles,

		Variants,

		OverlayNames: Graph.TierChangingOverlays.clone(),
	}
}

/// Whether a dispatch value names a real host tier.
pub fn Is_Host_Tier(Value: &str) -> bool { HostTiers.contains(&Value) }
