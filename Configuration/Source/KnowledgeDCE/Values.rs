//! # KnowledgeDCE::Values: the normalized inputs the DCE machine joins
//!
//! ## Contract
//!
//! - `Values`: every source the machine ingests, normalized into owned Rust
//!   values: the compiled-in profile descriptors, the resolved profile
//!   environments, the Rust tier capability table, the Common IPC route tables,
//!   the authored overlay/pin/shim facts and the Rest fact counts.
//! - `Descriptor::Graph_JSON` / `Descriptor::Plan_JSON`: the raw descriptor
//!   shape used by the knowledge graph digest, and the renamed shape the plan
//!   publishes (`CargoProfile`, `PresetCompile`, `RouteFeatures`).
//!
//! ## Limits
//!
//! - Holds data only; `Ingest` owns reading and parsing, `Decide` owns the
//!   per-profile evaluation.

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use ::Generator::KnowledgeDCE::JSON::{Object, Strings};

/// One generated route profile descriptor, owned so the machine can sort and
/// emit it as JSON.
#[derive(Clone, Debug)]
pub struct Descriptor {
	pub Name: String,

	pub Base: String,

	pub Reactor: bool,

	pub Cargo_Profile: String,

	pub Preset: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Preset_Compile: String,

	pub LandRoute: String,

	pub Variant: String,

	pub Pack: String,

	pub Boot: bool,

	pub Product: String,

	pub Flavor: String,

	pub Icon: String,

	pub Route_Features: Vec<String>,

	pub DevLog: bool,

	pub Features: Vec<String>,
}

impl Descriptor {
	/// The raw descriptor shape the knowledge graph hashes.
	pub fn Graph_JSON(&self) -> Value {
		Object(vec![
			("Name", Value::String(self.Name.clone())),
			("Base", Value::String(self.Base.clone())),
			("Reactor", Value::Bool(self.Reactor)),
			("Cargo_Profile", Value::String(self.Cargo_Profile.clone())),
			("Preset", Value::String(self.Preset.clone())),
			("Shell", Value::String(self.Shell.clone())),
			("Workbench", Value::String(self.Workbench.clone())),
			("ExtensionHost", Value::String(self.ExtensionHost.clone())),
			("Transport", Value::String(self.Transport.clone())),
			("Preset_Compile", Value::String(self.Preset_Compile.clone())),
			(
				Common::Domain::Route::Environment::Route,
				Value::String(self.LandRoute.clone()),
			),
			("Variant", Value::String(self.Variant.clone())),
			("Pack", Value::String(self.Pack.clone())),
			("Boot", Value::Bool(self.Boot)),
			("Product", Value::String(self.Product.clone())),
			("Flavor", Value::String(self.Flavor.clone())),
			("Icon", Value::String(self.Icon.clone())),
			("Route_Features", Strings(&self.Route_Features)),
			("DevLog", Value::Bool(self.DevLog)),
			("Features", Strings(&self.Features)),
		])
	}

	/// The renamed descriptor shape the plan publishes.
	pub fn Plan_JSON(&self) -> Value {
		Object(vec![
			("Name", Value::String(self.Name.clone())),
			("Base", Value::String(self.Base.clone())),
			("Reactor", Value::Bool(self.Reactor)),
			("CargoProfile", Value::String(self.Cargo_Profile.clone())),
			("Preset", Value::String(self.Preset.clone())),
			("Shell", Value::String(self.Shell.clone())),
			("Workbench", Value::String(self.Workbench.clone())),
			("ExtensionHost", Value::String(self.ExtensionHost.clone())),
			("Transport", Value::String(self.Transport.clone())),
			("PresetCompile", Value::String(self.Preset_Compile.clone())),
			(
				Common::Domain::Route::Environment::Route,
				Value::String(self.LandRoute.clone()),
			),
			("Variant", Value::String(self.Variant.clone())),
			("Pack", Value::String(self.Pack.clone())),
			("Boot", Value::Bool(self.Boot)),
			("Product", Value::String(self.Product.clone())),
			("Flavor", Value::String(self.Flavor.clone())),
			("Icon", Value::String(self.Icon.clone())),
			("RouteFeatures", Strings(&self.Route_Features)),
			("Features", Strings(&self.Features)),
			("DevLog", Value::Bool(self.DevLog)),
		])
	}
}

/// One row of the tier capability table (`CodegenTier::Output::Tier::Table`).
#[derive(Clone, Debug)]
pub struct TierRow {
	pub Allowed: Vec<String>,

	pub Default: String,

	pub Key: String,

	pub TypeCapability: String,
}

impl TierRow {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("Allowed", Strings(&self.Allowed)),
			("Default", Value::String(self.Default.clone())),
			("Key", Value::String(self.Key.clone())),
			("TypeCapability", Value::String(self.TypeCapability.clone())),
		])
	}
}

/// One row of `Build::Define::Table`.
#[derive(Clone, Debug)]
pub struct DefineRow {
	pub Define: String,

	pub Env: String,

	pub Default: String,

	pub Kind: String,
}

impl DefineRow {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("Default", Value::String(self.Default.clone())),
			("Define", Value::String(self.Define.clone())),
			("Env", Value::String(self.Env.clone())),
			("Kind", Value::String(self.Kind.clone())),
		])
	}
}

/// One authored flavor overlay's tier and `ProductFlavor` delta.
#[derive(Clone, Debug, Default)]
pub struct Overlay {
	pub Tiers: BBTreeMap<String, String>,

	pub ProductFlavor: Option<String>,
}

/// The compact Rest fact counts the plan publishes.
#[derive(Clone, Debug, Default)]
pub struct Facts {
	pub Services: usize,

	pub Consumers: usize,

	pub Channels: usize,

	pub Commands: usize,

	pub ServicesBySide: BBTreeMap<String, usize>,

	pub ServiceIDs: Vec<String>,
}

impl Facts {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("Services", Value::from(self.Services as u64)),
			("Consumers", Value::from(self.Consumers as u64)),
			("Channels", Value::from(self.Channels as u64)),
			("Commands", Value::from(self.Commands as u64)),
			(
				"ServicesBySide",
				::Generator::KnowledgeDCE::JSON::CountMap(&self.ServicesBySide),
			),
			("ServiceIDs", Strings(&self.ServiceIDs)),
		])
	}
}

/// Every normalized source value the DCE machine joins.
#[derive(Clone, Debug)]
pub struct Values {
	pub ProfileDescriptors: Vec<Descriptor>,

	pub ProfileEnvs: BBTreeMap<String, BBTreeMap<String, String>>,

	pub TierRows: BBTreeMap<String, TierRow>,

	pub ChannelRouteTier: BBTreeMap<String, String>,

	pub ChannelRouteAlias: BBTreeMap<String, String>,

	pub RoutePredicatePrefixes: Vec<String>,

	pub ChannelPrefixes: Vec<String>,

	pub MountainOwnedRoutes: Vec<String>,

	pub ShimLevels: Vec<String>,

	pub Overlays: BBTreeMap<String, Overlay>,

	pub DefineTable: Vec<DefineRow>,

	pub Facts: Facts,
}
