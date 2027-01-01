//! # FeatureCore::Graph: the canonical feature graph as typed derived rows
//!
//! ## Contract
//!
//! - The graph is derived from the canonical `Core` rows only: feature nodes
//!   (`Feature/<Owner>::<ID>`), capability nodes (`Capability/Tier.<Name>`),
//!   profile nodes (`Profile/<Name>`), gate nodes (`Gate/<Key>`) and projection
//!   nodes (`Projection/<Key>`).
//! - Edges carry the relationships: `Requires` (feature -> feature), `Tier`
//!   (feature -> capability, with the required value), `Enables` (profile ->
//!   enabled feature), `ProfileCapability` (profile -> capability value),
//!   `TierFeature` (capability -> Cargo feature), `CapabilityGate` (capability
//!   -> gate) and `GateFeature` (gate -> Cargo feature).
//! - `Rows(Core)` projects every node and edge into flat `FeatureGraph` redb
//!   rows; `Publish_To`/`Publish` replace the `DerivedFeatureGraph` table
//!   through `LibraryStore::Derived::Publish` (never JSON).
//! - `Invariant(Core)` proves closure and exhaustiveness: every registry row
//!   has a node, every declared dependency/profile/capability/gate/projection
//!   has its edge or node, every edge endpoint exists and no key repeats.
//!
//! ## Limits
//!
//! - Pure projection of `Core`; no file reads and no writes except the explicit
//!   `Publish`/`Publish_To` store call.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use ::FeatureCore::{
	Model::{Core, FeatureDef, FeatureSnapshot, InvariantRow, Policy},
	Registry,
};

use super::Contract;

fn Feature_Key(Owner:&str, ID:&str) -> String {

	format!("Feature/{Owner}::{ID}")
}

fn Capability_Key(Name:&str) -> String { format!("Capability/Tier.{Name}") }

fn Profile_Key(Name:&str) -> String { format!("Profile/{Name}") }

fn Gate_Key(Key:&str) -> String { format!("Gate/{Key}") }

fn Projection_Key(Key:&str) -> String { format!("Projection/{Key}") }

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn {
		Name:Name.to_string(),

		Value:Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Flag(Name:&str, Value:bool) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn {
		Name:Name.to_string(),

		Value:Store::Derived::Value::DerivedValueEnum::Flag(Value),
	}
}

fn List(Name:&str, Values:Vec<String>) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn {
		Name:Name.to_string(),

		Value:Store::Derived::Value::DerivedValueEnum::TextList(Values),
	}
}

fn Row(
	Key:String,

	Values:Vec<Store::Derived::Column::DerivedColumn>,

	Provenance:&str,

	Digest:&str,
) -> Store::Derived::Row::DerivedRowType {

	Store::Derived::Row::DerivedRowType {
		Kind:Store::Derived::Kind::DerivedKindEnum::FeatureGraph,

		Key,

		Values,

		Provenance:Provenance.to_string(),

		Source_Digest:Digest.to_string(),
	}
}

fn Edge_Key(Kind:&str, From:&str, To:&str) -> String {

	format!("Edge/{Kind}/{From}->{To}")
}

/// Project the canonical feature graph into flat `FeatureGraph` derived rows.
pub fn Rows(Core:&Core) -> Vec<Store::Derived::Row::DerivedRowType> {

	let Provenance = format!("{}@{}", Contract::DomainID, Contract::Version);

	let Digest = Core.Digest.as_str();

	let mut Rows:Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Push = |Key:String, Values:Vec<Store::Derived::Column::DerivedColumn>| {
		if Seen.insert(Key.clone()) {
			Rows.push(Row(Key, Values, Provenance.as_str(), Digest));
		}
	};

	for Def in &Core.Features {
		let Key = Feature_Key(Def.Owner.as_str(), Def.ID.as_str());

		let Values = vec![
			Text("Type", "Node"),

			Text("Kind", "Feature"),

			Text("ID", Def.ID.as_str()),

			Text("Owner", Def.Owner.as_str()),

			Text("Domain", Def.Domain.as_str()),

			Text("Strategy", Def.Strategy.Key()),

			Text("Policy", Def.Policy.Key()),

			List("Requires", Def.Requires.clone()),

			List("Hosts", Def.Hosts.clone()),

			List("Workbenches", Def.Workbenches.clone()),

			List("ExtensionHosts", Def.ExtensionHosts.clone()),

			List("Transports", Def.Transports.clone()),

			List("Tiers", Def.Tiers.clone()),

			List("Profiles", Def.Profiles.clone()),

			List("Flavors", Def.Flavors.clone()),

			Text("NonReactor", Def.NonReactor.as_str()),

			Text("Reactor", Def.Reactor.as_str()),

			List("TestHooks", Def.TestHooks.clone()),

			Text("Provenance", Def.Provenance.as_str()),

			Text("Summary", Def.Summary.as_str()),
		];

		Push(Key, Values);
	}

	for Def in &Core.Capabilities {
		Push(
			Capability_Key(Def.Name.as_str()),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Capability"),

				Text("ID", Def.ID.as_str()),

				Text("Name", Def.Name.as_str()),

				Text("Domain", Def.Domain.as_str()),

				Text("Default", Def.Default.as_str()),

				List("Values", Def.Values.clone()),

				List("Defines", Def.Defines.clone()),

				Text("Strategy", Def.Strategy.Key()),

				Text("TierGate", Def.TierGate.Key()),

				Text("TierRationale", Def.TierRationale.as_str()),

				Text("NonReactor", Def.NonReactor.as_str()),

				Text("Reactor", Def.Reactor.as_str()),

				List("TestHooks", Def.TestHooks.clone()),

				Text("Summary", Def.Summary.as_str()),
			],
		);
	}

	for Snapshot in &Core.Profiles {
		let Enabled:Vec<String> = Snapshot
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| format!("{}::{}", Each.Owner, Each.ID))
			.collect();

		let Capabilities:Vec<String> = Snapshot
			.Capabilities
			.iter()
			.map(|(Name, Value)| format!("{Name}={Value}"))
			.collect();

		let Defines:Vec<String> = Snapshot
			.Defines
			.iter()
			.map(|(Name, Value)| format!("{Name}={Value}"))
			.collect();

		let Conformance:Vec<String> = Snapshot
			.Conformance
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}",

					Each.Feature,

					Each.Family,

					Each.Availability.Key()
				)
			})
			.collect();

		Push(
			Profile_Key(Snapshot.Profile.as_str()),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Profile"),

				Text("ID", Snapshot.Profile.as_str()),

				Text("Base", Snapshot.Base.as_str()),

				Text("Flavor", Snapshot.Flavor.as_str()),

				Text("Shell", Snapshot.Shell.as_str()),

				Text("Workbench", Snapshot.Workbench.as_str()),

				Text("ExtensionHost", Snapshot.ExtensionHost.as_str()),

				Text("Transport", Snapshot.Transport.as_str()),

				Text("Classification", Snapshot.Classification.as_str()),

				Flag("Reactor", Snapshot.Reactor),

				Text("CargoProfile", Snapshot.CargoProfile.as_str()),

				List("CargoFeatures", Snapshot.CargoFeatures.clone()),

				List("ProfileFeatures", Snapshot.ProfileFeatures.clone()),

				List("DerivedFeatures", Snapshot.DerivedFeatures.clone()),

				List("Capabilities", Capabilities),

				List("Defines", Defines),

				List("EnabledFeatures", Enabled),

				List("Conformance", Conformance),
			],
		);
	}

	for Row in Registry::Features()
		.iter()
		.filter(|Each| matches!(Each.Policy, Policy::Route))

	{
		let Key = Gate_Key(Row.ID);

		Push(
			Key.clone(),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Gate"),

				Text("GateKind", "Route"),

				Text("ID", Row.ID),

				Text("Feature", &format!("{}::{}", Row.Owner, Row.ID)),

				Text("Capability", ""),

				Text("Value", ""),
			],
		);

		let Feature = Feature_Key(Row.Owner, Row.ID);

		Push(
			Edge_Key("GateFeature", Key.as_str(), Feature.as_str()),

			vec![
				Text("Type", "Edge"),

				Text("Kind", "GateFeature"),

				Text("From", Key.as_str()),

				Text("To", Feature.as_str()),
			],
		);
	}

	for Row in Registry::Tier_Feature_Rows() {
		let Key = Gate_Key(Row.Key);

		let Capability_Node =
			Capability_Key(Row.Key.strip_prefix("Tier").unwrap_or(Row.Key));

		let Feature = Feature_Key("Mountain", Row.Feature);

		Push(
			Key.clone(),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Gate"),

				Text("GateKind", "Tier"),

				Text("ID", Row.Key),

				Text("Feature", &format!("Mountain::{}", Row.Feature)),

				Text("Capability", Capability_Node.as_str()),

				Text("Value", Row.Value),
			],
		);

		Push(
			Edge_Key("CapabilityGate", Capability_Node.as_str(), Key.as_str()),

			vec![
				Text("Type", "Edge"),

				Text("Kind", "CapabilityGate"),

				Text("From", Capability_Node.as_str()),

				Text("To", Key.as_str()),

				Text("Value", Row.Value),
			],
		);

		Push(
			Edge_Key("GateFeature", Key.as_str(), Feature.as_str()),

			vec![
				Text("Type", "Edge"),

				Text("Kind", "GateFeature"),

				Text("From", Key.as_str()),

				Text("To", Feature.as_str()),
			],
		);
	}

	{
		let Key = Gate_Key("Flag.MistDNS");

		let Feature = Feature_Key("Mountain", "MistDNS");

		Push(
			Key.clone(),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Gate"),

				Text("GateKind", "Flag"),

				Text("ID", "Flag.MistDNS"),

				Text("Feature", "Mountain::MistDNS"),

				Text("Capability", ""),

				Text("Value", "truthy"),
			],
		);

		Push(
			Edge_Key("GateFeature", Key.as_str(), Feature.as_str()),

			vec![
				Text("Type", "Edge"),

				Text("Kind", "GateFeature"),

				Text("From", Key.as_str()),

				Text("To", Feature.as_str()),
			],
		);
	}

	for &(Key, Path, Consumer, Format, Producer) in Contract::Projections {
		Push(
			Projection_Key(Key),

			vec![
				Text("Type", "Node"),

				Text("Kind", "Projection"),

				Text("ID", Key),

				Text("Path", Path),

				Text("Consumer", Consumer),

				Text("Format", Format),

				Text("Producer", Producer),
			],
		);
	}

	for Def in &Core.Features {
		let From = Feature_Key(Def.Owner.as_str(), Def.ID.as_str());

		for Requirement in &Def.Requires {
			if Requirement.starts_with("Tier.") {
				let To = format!("Capability/{Requirement}");

				Push(
					Edge_Key("Tier", From.as_str(), To.as_str()),

					vec![
						Text("Type", "Edge"),

						Text("Kind", "Tier"),

						Text("From", From.as_str()),

						Text("To", To.as_str()),
					],
				);
			} else if let Some(Target) = Registry::Find_Feature(Requirement) {
				let To = Feature_Key(Target.Owner, Target.ID);

				Push(
					Edge_Key("Requires", From.as_str(), To.as_str()),

					vec![
						Text("Type", "Edge"),

						Text("Kind", "Requires"),

						Text("From", From.as_str()),

						Text("To", To.as_str()),
					],
				);
			}
		}

		for Requirement in &Def.Tiers {
			if let Some((Capability, Value)) = Requirement.split_once('=') {
				let To = Capability_Key(Capability);

				Push(
					Edge_Key("Tier", From.as_str(), To.as_str()),

					vec![
						Text("Type", "Edge"),

						Text("Kind", "Tier"),

						Text("From", From.as_str()),

						Text("To", To.as_str()),

						Text("Value", Value),
					],
				);
			}
		}
	}

	for Snapshot in &Core.Profiles {
		let From = Profile_Key(Snapshot.Profile.as_str());

		for Feature in Snapshot.Features.iter().filter(|Each| Each.Enabled) {
			let To = Feature_Key(Feature.Owner.as_str(), Feature.ID.as_str());

			Push(
				Edge_Key("Enables", From.as_str(), To.as_str()),

				vec![
					Text("Type", "Edge"),

					Text("Kind", "Enables"),

					Text("From", From.as_str()),

					Text("To", To.as_str()),

					Text("Value", Feature.Availability.Key()),
				],
			);
		}

		for (Name, Value) in &Snapshot.Capabilities {
			let To = Capability_Key(Name);

			Push(
				Edge_Key("ProfileCapability", From.as_str(), To.as_str()),

				vec![
					Text("Type", "Edge"),

					Text("Kind", "ProfileCapability"),

					Text("From", From.as_str()),

					Text("To", To.as_str()),

					Text("Value", Value.as_str()),
				],
			);
		}
	}

	Rows
}

fn Column_Text<'a>(
	Row:&'a Store::Derived::Row::DerivedRowType,

	Name:&str,
) -> Option<&'a str> {

	match Row.Column(Name) {
		Some(Store::Derived::Value::DerivedValueEnum::Text(Value)) => Some(Value.as_str()),

		_ => None,
	}
}

/// Prove graph closure and exhaustiveness over the canonical core rows.
pub fn Invariant(Core:&Core) -> InvariantRow {

	let Rows = Rows(Core);

	let mut Problems:Vec<String> = Vec::new();

	let mut Node_Keys:BBTreeSet<String> = BBTreeSet::new();

	let mut Edge_Triples:BBTreeSet<(String, String, String)> = BBTreeSet::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Row in &Rows {
		if !Seen.insert(Row.Key.clone()) {
			Problems.push(format!("duplicate graph row `{}`", Row.Key));
		}

		match Column_Text(Row, "Type") {
			Some("Node") => {
				Node_Keys.insert(Row.Key.clone());
			},

			Some("Edge") => {
				let Kind =
					Column_Text(Row, "Kind").unwrap_or_default().to_string();

				let From =
					Column_Text(Row, "From").unwrap_or_default().to_string();

				Edge_Triples.insert((
					Kind,

					From,

					Column_Text(Row, "To").unwrap_or_default().to_string(),
				));
			},

			_ => {
				Problems.push(format!(
					"graph row `{}` has no Node/Edge type",

					Row.Key
				))
			},
		}
	}

	for Row in &Rows {
		if Column_Text(Row, "Type") != Some("Edge") {
			continue;
		}

		let From = Column_Text(Row, "From").unwrap_or_default();

		let To = Column_Text(Row, "To").unwrap_or_default();

		if !Node_Keys.contains(From) {
			Problems.push(format!(
				"edge `{}` starts at missing node `{From}`",

				Row.Key
			));
		}

		if !Node_Keys.contains(To) {
			Problems.push(format!(
				"edge `{}` ends at missing node `{To}`",

				Row.Key
			));
		}
	}

	for Def in &Core.Features {
		let Key = Feature_Key(Def.Owner.as_str(), Def.ID.as_str());

		if !Node_Keys.contains(&Key) {
			Problems.push(format!("missing feature node `{Key}`"));
		}

		for Requirement in &Def.Requires {
			let (Kind, To) = match Requirement.strip_prefix("Tier.") {
				Some(Name) => ("Tier", Capability_Key(Name)),

				None => {
					match Registry::Find_Feature(Requirement) {
						Some(Target) => {
							("Requires", Feature_Key(Target.Owner, Target.ID))
						},

						None => {
							Problems.push(format!(
								"feature `{Key}` requirement `{Requirement}` resolves to no graph node"
							));

							continue;
						},
					}
				},
			};

			if !Edge_Triples.contains(&(
				Kind.to_string(),

				Key.clone(),

				To.clone(),
			)) {
				Problems
					.push(format!("missing `{Kind}` edge `{Key}` -> `{To}`"));
			}
		}

		for Requirement in &Def.Tiers {
			match Requirement.split_once('=') {
				Some((Capability, _)) => {
					let To = Capability_Key(Capability);

					if !Edge_Triples.contains(&(
						"Tier".to_string(),

						Key.clone(),

						To.clone(),
					)) {
						Problems.push(format!(
							"missing `Tier` edge `{Key}` -> `{To}`"
						));
					}
				},

				None => {
					Problems.push(format!(
						"feature `{Key}` tier requirement `{Requirement}` is not Capability=Value"
					))
				},
			}
		}
	}

	for Def in &Core.Capabilities {
		let Key = Capability_Key(Def.Name.as_str());

		if !Node_Keys.contains(&Key) {
			Problems.push(format!("missing capability node `{Key}`"));
		}
	}

	for Snapshot in &Core.Profiles {
		let From = Profile_Key(Snapshot.Profile.as_str());

		if !Node_Keys.contains(&From) {
			Problems.push(format!("missing profile node `{From}`"));
		}

		for Feature in Snapshot.Features.iter().filter(|Each| Each.Enabled) {
			let To = Feature_Key(Feature.Owner.as_str(), Feature.ID.as_str());

			if !Edge_Triples.contains(&(
				"Enables".to_string(),

				From.clone(),

				To.clone(),
			)) {
				Problems
					.push(format!("missing `Enables` edge `{From}` -> `{To}`"));
			}
		}

		for Name in Snapshot.Capabilities.keys() {
			let To = Capability_Key(Name);

			if !Edge_Triples.contains(&(
				"ProfileCapability".to_string(),

				From.clone(),

				To.clone(),
			)) {
				Problems.push(format!(
					"missing `ProfileCapability` edge `{From}` -> `{To}`"
				));
			}
		}
	}

	for &(Key, ..) in Contract::Projections {
		let Node = Projection_Key(Key);

		if !Node_Keys.contains(&Node) {
			Problems.push(format!("missing projection node `{Node}`"));
		}
	}

	for Row in Registry::Features()
		.iter()
		.filter(|Each| matches!(Each.Policy, Policy::Route))

	{
		let Gate = Gate_Key(Row.ID);

		let Feature = Feature_Key(Row.Owner, Row.ID);

		if !Node_Keys.contains(&Gate) {
			Problems.push(format!("missing route gate node `{Gate}`"));
		}

		if !Edge_Triples.contains(&("GateFeature".to_string(), Gate, Feature)) {
			Problems.push(format!(
				"missing `GateFeature` edge for route gate `{}`",

				Row.ID
			));
		}
	}

	for Row in Registry::Tier_Feature_Rows() {
		let Gate = Gate_Key(Row.Key);

		let Capability_Node =
			Capability_Key(Row.Key.strip_prefix("Tier").unwrap_or(Row.Key));

		let Feature = Feature_Key("Mountain", Row.Feature);

		if !Node_Keys.contains(&Gate) {
			Problems.push(format!("missing tier gate node `{Gate}`"));
		}

		if !Edge_Triples.contains(&(
			"CapabilityGate".to_string(),

			Capability_Node,

			Gate.clone(),
		)) {
			Problems.push(format!(
				"missing `CapabilityGate` edge for tier gate `{}`",

				Row.Key
			));
		}

		if !Edge_Triples.contains(&("GateFeature".to_string(), Gate, Feature)) {
			Problems.push(format!(
				"missing `GateFeature` edge for tier gate `{}`",

				Row.Key
			));
		}
	}

	{
		let Gate = Gate_Key("Flag.MistDNS");

		let Feature = Feature_Key("Mountain", "MistDNS");

		if !Node_Keys.contains(&Gate) {
			Problems.push(format!("missing flag gate node `{Gate}`"));
		}

		if !Edge_Triples.contains(&("GateFeature".to_string(), Gate, Feature)) {
			Problems.push(String::from(
				"missing `GateFeature` edge for flag gate `MistDNS`",
			));
		}
	}

	InvariantRow {
		ID:"graph-complete".to_string(),

		Ok:Problems.is_empty(),

		Detail:match Problems.is_empty() {
			true => {
				format!(
					"{} graph rows ({} nodes, {} edges) close every feature, capability, profile, gate and projection",

					Rows.len(),

					Node_Keys.len(),

					Rows.len() - Node_Keys.len()
				)
			},

			false => Problems.join("; "),
		},
	}
}

/// Publish the canonical feature graph rows to an explicit store path.
///
/// # Errors
///
/// Returns the store error when row validation, encoding or the redb
/// transaction fails.
pub fn Publish_To(StorePath:&Path, Core:&Core) -> Result<usize, String> {

	let Rows = Rows(Core);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

/// Derive the canonical core and publish its graph rows to
/// `<Root>/Target/Knowledge.redb`.
///
/// # Errors
///
/// Returns the derivation or store error.
pub fn Publish(Root:&Path) -> Result<usize, String> {

	let Core = super::Derive::Fn(Root)?;

	let Rows = Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),

		&Core,
	)?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Rows)
}

/// The resolved Cargo features of one profile from the graph's typed core,
/// or `None` when the profile is not generated.
pub fn Profile_Cargo_Features(Core:&Core, Name:&str) -> Option<Vec<String>> {

	Core.Profiles
		.iter()
		.find(|Each| Each.Profile == Name)
		.map(|Each| Each.CargoFeatures.clone())
}

/// The strategy key of one feature row in the graph, or `None` when unknown.
pub fn Feature_Strategy(
	Core:&Core,

	Owner:&str,

	ID:&str,
) -> Option<&'static str> {

	Core.Features
		.iter()
		.find(|Each| Each.Owner == Owner && Each.ID == ID)
		.map(|Each| Each.Strategy.Key())
}
