//! # KnowledgeDCE::Graph: join the ingested values into one knowledge graph
//!
//! ## Contract
//!
//! - `Build(Values) -> Graph`: join capabilities, overlays, route mirrors,
//!   define rows, profile descriptors and Rest fact counts into the graph the
//!   downstream stages read.
//! - `Graph::JSON`: the canonical graph shape whose sorted-key digest is the
//!   `knowledge` stage digest.
//! - `Graph::Digest`: SHA-256 of the canonical graph JSON.
//!
//! ## Limits
//!
//! - The graph is a value snapshot; it holds no file handles and writes
//!   nothing.

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use ::Generator::KnowledgeDCE::JSON::{
	Canonical,
	Object,
	SHA256,
	StrMap,
	Strings,
};

use super::Values::{Descriptor, Facts, Overlay, TierRow, Values};

/// One capability row in the graph.
#[derive(Clone, Debug)]
pub struct Capability {
	pub Allowed: Vec<String>,

	pub Default: String,

	pub Key: String,

	pub TypeCapability: String,
}

impl Capability {
	pub fn JSON(&self) -> Value {
		Object(vec![
			("Allowed", Strings(&self.Allowed)),
			("Default", Value::String(self.Default.clone())),
			("Key", Value::String(self.Key.clone())),
			("TypeCapability", Value::String(self.TypeCapability.clone())),
		])
	}
}

/// One overlay row in the graph.
#[derive(Clone, Debug)]
pub struct GraphOverlay {
	pub Tiers: BBTreeMap<String, String>,

	pub ProductFlavor: Option<String>,

	pub TierChanging: bool,
}

impl GraphOverlay {
	pub fn JSON(&self) -> Value {
		Object(vec![
			(
				"ProductFlavor",
				::Generator::KnowledgeDCE::JSON::Nullable(&self.ProductFlavor),
			),
			("TierChanging", Value::Bool(self.TierChanging)),
			("Tiers", StrMap(&self.Tiers)),
		])
	}
}

/// The graph's joined view of the Rest facts.
#[derive(Clone, Debug)]
pub struct GraphFacts {
	pub Services: usize,

	pub Consumers: usize,

	pub Channels: usize,

	pub Commands: usize,

	pub ServicesBySide: BBTreeMap<String, usize>,

	pub ServiceIDs: Vec<String>,
}

impl GraphFacts {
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

/// The joined knowledge graph.
#[derive(Clone, Debug)]
pub struct Graph {
	pub Capabilities: BBTreeMap<String, Capability>,

	pub ShimLevels: Vec<String>,

	pub Overlays: BBTreeMap<String, GraphOverlay>,

	pub OverlayNames: Vec<String>,

	pub TierChangingOverlays: Vec<String>,

	pub ChannelRouteTier: BBTreeMap<String, String>,

	pub ChannelRouteAlias: BBTreeMap<String, String>,

	pub RoutePredicatePrefixes: Vec<String>,

	pub ChannelPrefixes: Vec<String>,

	pub MountainOwnedRoutes: Vec<String>,

	pub DefineTable: Vec<super::Values::DefineRow>,

	pub Profiles: BBTreeMap<String, Descriptor>,

	pub ProfileNames: Vec<String>,

	pub Facts: GraphFacts,
}

impl Graph {
	/// Join the ingested values into the graph.
	fn From_Values(Values: &Values) -> Graph {
		let Capabilities: BBTreeMap<String, Capability> = Values
			.TierRows
			.iter()
			.map(|(Name, Row)| {
				(
					Name.clone(),
					Capability {
						Allowed: Row.Allowed.clone(),
						Default: Row.Default.clone(),
						Key: Row.Key.clone(),
						TypeCapability: Row.TypeCapability.clone(),
					},
				)
			})
			.collect();

		let Overlays: BBTreeMap<String, GraphOverlay> = Values
			.Overlays
			.iter()
			.map(|(Name, Row)| {
				(
					Name.clone(),
					GraphOverlay {
						Tiers: Row.Tiers.clone(),
						ProductFlavor: Row.ProductFlavor.clone(),
						TierChanging: !Row.Tiers.is_empty(),
					},
				)
			})
			.collect();

		let OverlayNames: Vec<String> = Overlays.keys().cloned().collect();

		let TierChangingOverlays: Vec<String> = Overlays
			.iter()
			.filter(|(_, Row)| Row.TierChanging)
			.map(|(Name, _)| Name.clone())
			.collect();

		let mut Profiles: BBTreeMap<String, Descriptor> = BBTreeMap::new();

		let mut ProfileNames: Vec<String> = Vec::new();

		for Descriptor in &Values.ProfileDescriptors {
			Profiles.insert(Descriptor.Name.clone(), Descriptor.clone());

			ProfileNames.push(Descriptor.Name.clone());
		}

		let Facts = GraphFacts {
			Services: Values.Facts.Services,

			Consumers: Values.Facts.Consumers,

			Channels: Values.Facts.Channels,

			Commands: Values.Facts.Commands,

			ServicesBySide: Values.Facts.ServicesBySide.clone(),

			ServiceIDs: Values.Facts.ServiceIDs.clone(),
		};

		Graph {
			Capabilities,

			ShimLevels: Values.ShimLevels.clone(),

			Overlays,

			OverlayNames,

			TierChangingOverlays,

			ChannelRouteTier: Values.ChannelRouteTier.clone(),

			ChannelRouteAlias: Values.ChannelRouteAlias.clone(),

			RoutePredicatePrefixes: Values.RoutePredicatePrefixes.clone(),

			ChannelPrefixes: Values.ChannelPrefixes.clone(),

			MountainOwnedRoutes: Values.MountainOwnedRoutes.clone(),

			DefineTable: Values.DefineTable.clone(),

			Profiles,

			ProfileNames,

			Facts,
		}
	}

	/// The canonical graph shape whose digest is the `knowledge` stage digest.
	pub fn JSON(&self) -> Value {
		let Capabilities: Value = Value::Object(
			self.Capabilities
				.iter()
				.map(|(Name, Row)| (Name.clone(), Row.JSON()))
				.collect(),
		);

		let Overlays: Value = Value::Object(
			self.Overlays
				.iter()
				.map(|(Name, Row)| (Name.clone(), Row.JSON()))
				.collect(),
		);

		let Profiles: Value = Value::Object(
			self.Profiles
				.iter()
				.map(|(Name, Row)| (Name.clone(), Row.Graph_JSON()))
				.collect(),
		);

		Object(vec![
			("Capabilities", Capabilities),
			("ShimLevels", Strings(&self.ShimLevels)),
			("Overlays", Overlays),
			("OverlayNames", Strings(&self.OverlayNames)),
			("TierChangingOverlays", Strings(&self.TierChangingOverlays)),
			("ChannelRouteTier", StrMap(&self.ChannelRouteTier)),
			("ChannelRouteAlias", StrMap(&self.ChannelRouteAlias)),
			("RoutePredicatePrefixes", Strings(&self.RoutePredicatePrefixes)),
			("ChannelPrefixes", Strings(&self.ChannelPrefixes)),
			("MountainOwnedRoutes", Strings(&self.MountainOwnedRoutes)),
			(
				"DefineTable",
				Value::Array(
					self.DefineTable.iter().map(|Row| Row.JSON()).collect(),
				),
			),
			("Profiles", Profiles),
			("ProfileNames", Strings(&self.ProfileNames)),
			("Facts", self.Facts.JSON()),
		])
	}

	/// SHA-256 of the canonical graph JSON.
	pub fn Digest(&self) -> String { SHA256(&Canonical(&self.JSON())) }
}

impl Graph {
	/// Join the ingested values into the graph.
	pub fn Build(Values: &Values) -> Graph { Graph::From_Values(Values) }
}

/// Join the ingested values into the graph.
///
/// Module-level entry for consumers that path through
/// `crate::KnowledgeDCE::Graph::Build` rather than the `Graph` type.
pub fn Build(Values: &Values) -> Graph { Graph::From_Values(Values) }

/// The graph's overlay view of one `Overlay` value (kept for symmetry with
/// the JavaScript `Graph.Overlays` shape).
pub fn Overlay_JSON(Row: &Overlay) -> Value {
	Object(vec![
		(
			"ProductFlavor",
			::Generator::KnowledgeDCE::JSON::Nullable(&Row.ProductFlavor),
		),
		("TierChanging", Value::Bool(!Row.Tiers.is_empty())),
		("Tiers", StrMap(&Row.Tiers)),
	])
}

/// The graph's capability view of one `TierRow` value.
pub fn Capability_Of(Row: &TierRow) -> Capability {
	Capability {
		Allowed: Row.Allowed.clone(),

		Default: Row.Default.clone(),

		Key: Row.Key.clone(),

		TypeCapability: Row.TypeCapability.clone(),
	}
}

/// The graph's fact view of one `Facts` value.
pub fn Graph_Facts_Of(Row: &Facts) -> GraphFacts {
	GraphFacts {
		Services: Row.Services,

		Consumers: Row.Consumers,

		Channels: Row.Channels,

		Commands: Row.Commands,

		ServicesBySide: Row.ServicesBySide.clone(),

		ServiceIDs: Row.ServiceIDs.clone(),
	}
}
