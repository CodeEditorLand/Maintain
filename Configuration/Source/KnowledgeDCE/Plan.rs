//! # KnowledgeDCE::Plan: assemble the DCE plan from graph, decisions and services
//!
//! ## Contract
//!
//! - `BuildPlan(Graph, Decisions, Services) -> Value`: the `knowledge-dce/5`
//!   plan `{Version, Summary, Overlays, Profiles, Variants, Services}`.
//! - `Summary.ProfileAssets[<name>]` is `{EmbeddedAssets, SchemeAssets}`;
//!   `Summary.ProfileIPCTiers[<name>]` is `{Tiers, Prefixes,
//!   ReachableRoutePrefixes}`.
//! - `Variants["<profile>+<Overlay>"]` carries only the delta against the
//!   profile: `ChangedTiers`, `Defines` (changed literals), `RouteDispatch` /
//!   `FallbackPrefixes` (null when unchanged), `NodePrefixes`,
//!   `WebSocketPrefixes`, `ReachableSides`, `DeadBranches`, `InvalidTiers`.
//!
//! ## Limits
//!
//! - Pure over its inputs; writes nothing. `Services` is `None` for
//!   `--NoServices` and for a failed service graph (`Plan.Services` is null).

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use ::Generator::KnowledgeDCE::JSON::{
	Canonical,
	CountMap,
	Nullable,
	Object,
	StrMap,
	Strings,
};

use super::{
	Decide::{
		DeadBranches_JSON,
		Decision,
		Decisions,
		Defines_JSON,
		InvalidTiers_JSON,
	},
	Graph::Graph,
	Services::ServicesOutcome,
};

/// The service prune candidates for one decision's reachable sides.
fn Prune_Candidates(
	Services:Option<&ServicesOutcome>,

	Decision:&Decision,
) -> Value {

	if let Some(Services) = Services {
		if let Some(Result) = &Services.Result {
			if let Some(Each) = Result
				.get("BySides")
				.and_then(|Map| Map.get(Decision.ReachableSides.join("+")))
				.filter(|Each| Each.is_array())

			{
				return Each.clone();
			}
		}
	}

	Value::Array(Vec::new())
}

/// Count dead-branch ids across one decision collection.
fn Branch_Counts<'a>(
	Branches:impl Iterator<Item = &'a Decision>,
) -> BBTreeMap<String, usize> {

	let mut Out:BBTreeMap<String, usize> = BBTreeMap::new();

	for Decision in Branches {
		for Branch in &Decision.DeadBranches {
			*Out.entry(Branch.ID.clone()).or_insert(0) += 1;
		}
	}

	Out
}

/// The `Summary.ProfileIPCTiers` row for one decision.
pub fn IPC_Tiers(Decision:&Decision) -> Value {

	let mut Tiers:BBTreeSet<String> = BBTreeSet::new();

	for Value in Decision.RouteDispatch.values() {
		Tiers.insert(Value.clone());
	}

	Tiers.insert(
		Decision
			.Tiers
			.get("IPC")
			.cloned()
			.unwrap_or_else(|| "Mountain".to_string()),
	);

	let Prefixes:Vec<String> = Decision.RouteDispatch.keys().cloned().collect();

	let Reachable:Vec<String> = Prefixes
		.iter()
		.filter(|Prefix| {
			Decision
				.RouteDispatch
				.get(*Prefix)
				.map(|Each| super::Decide::Is_Host_Tier(Each))
				.unwrap_or(false)
		})
		.cloned()
		.collect();

	Object(vec![
		("Tiers", Strings(&Tiers.into_iter().collect::<Vec<String>>())),

		("Prefixes", Strings(&Prefixes)),

		("ReachableRoutePrefixes", Strings(&Reachable)),
	])
}

/// Assemble the DCE plan.
pub fn BuildPlan(
	Graph:&Graph,

	Decisions:&Decisions,

	Services:Option<&ServicesOutcome>,
) -> Value {

	let mut Profiles:Vec<(String, Value)> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		Profiles.push((
			Name.clone(),

			Decision.Plan_JSON(Prune_Candidates(Services, Decision)),
		));
	}

	let mut Variants:Vec<(String, Value)> = Vec::new();

	for (Name, Variant) in &Decisions.Variants {
		let Decision = &Variant.Decision;

		let Base = &Decisions.Profiles[&Variant.Profile];

		let ChangedTiers:BBTreeMap<String, String> = Decision
			.Tiers
			.iter()
			.filter(|(Capability, Value)| {
				Base.Tiers.get(*Capability) != Some(*Value)
			})
			.map(|(Capability, Value)| (Capability.clone(), Value.clone()))
			.collect();

		let ChangedDefines:BBTreeMap<String, Option<String>> = Decision
			.Defines
			.iter()
			.filter(|(Define, Literal)| {
				Base.Defines.get(*Define) != Some(*Literal)
			})
			.map(|(Define, Literal)| (Define.clone(), Literal.clone()))
			.collect();

		let DispatchChanged = Canonical(&StrMap(&Decision.RouteDispatch))

			!= Canonical(&StrMap(&Base.RouteDispatch));

		Variants.push((
			Name.clone(),

			Object(vec![
				("Profile", Value::String(Variant.Profile.clone())),

				("Overlay", Value::String(Variant.Overlay.clone())),

				("ProductFlavor", Nullable(&Decision.ProductFlavor)),

				("ChangedTiers", StrMap(&ChangedTiers)),

				("Defines", Defines_JSON(&ChangedDefines)),

				("DynamicDefines", Strings(&Decision.DynamicDefines)),

				(
					"RouteDispatch",

					match DispatchChanged {
						true => StrMap(&Decision.RouteDispatch),

						false => Value::Null,
					},
				),

				(
					"FallbackPrefixes",

					match DispatchChanged {
						true => Strings(&Decision.FallbackPrefixes),

						false => Value::Null,
					},
				),

				("NodePrefixes", Strings(&Decision.NodePrefixes)),

				("WebSocketPrefixes", Strings(&Decision.WebSocketPrefixes)),

				("ReachableSides", Strings(&Decision.ReachableSides)),

				("DeadBranches", DeadBranches_JSON(&Decision.DeadBranches)),

				("InvalidTiers", InvalidTiers_JSON(&Decision.InvalidTiers)),
			]),
		));
	}

	let DeadBranchProfiles = Branch_Counts(Decisions.Profiles.values());

	let DeadBranchVariants =
		Branch_Counts(Decisions.Variants.values().map(|Each| &Each.Decision));

	let mut ProfileAssets:Vec<(String, Value)> = Vec::new();

	let mut ProfileIPCTiers:Vec<(String, Value)> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		ProfileAssets.push((
			Name.clone(),

			Object(vec![
				("EmbeddedAssets", Value::Bool(Decision.EmbeddedAssets)),

				(
					"SchemeAssets",

					Value::String(
						Decision
							.Tiers
							.get("SchemeAssets")
							.cloned()
							.unwrap_or_else(|| "Embedded".to_string()),
					),
				),
			]),
		));

		ProfileIPCTiers.push((Name.clone(), IPC_Tiers(Decision)));
	}

	let First = Graph
		.ProfileNames
		.first()
		.and_then(|Name| Decisions.Profiles.get(Name));

	let TierExtras:Vec<String> = First
		.map(|Decision| {
			Decision
				.Tiers
				.keys()
				.filter(|Capability| {
					!Graph.Capabilities.contains_key(*Capability)

						&& Capability.as_str() != "Shim"
				})
				.cloned()
				.collect()
		})
		.unwrap_or_default();

	let DefinesPerProfile =
		First.map(|Decision| Decision.Defines.len()).unwrap_or(0);

	let Summary = Object(vec![
		("Profiles", Value::from(Decisions.Profiles.len() as u64)),

		("Variants", Value::from(Decisions.Variants.len() as u64)),

		("Capabilities", Value::from(Graph.Capabilities.len() as u64)),

		("TierExtras", Strings(&TierExtras)),

		("SharedDefines", Value::from(Graph.DefineTable.len() as u64)),

		("DefinesPerProfile", Value::from(DefinesPerProfile as u64)),

		("RoutePrefixes", Value::from(Graph.ChannelPrefixes.len() as u64)),

		("PinnedPrefixes", Value::from(Graph.MountainOwnedRoutes.len() as u64)),

		("Overlays", Strings(&Graph.OverlayNames)),

		("TierChangingOverlays", Strings(&Graph.TierChangingOverlays)),

		("DeadBranchProfiles", CountMap(&DeadBranchProfiles)),

		("DeadBranchVariants", CountMap(&DeadBranchVariants)),

		(
			"ProfileAssets",

			Object(
				ProfileAssets
					.iter()
					.map(|(Name, Value)| (Name.as_str(), Value.clone()))
					.collect(),
			),
		),

		(
			"ProfileIPCTiers",

			Object(
				ProfileIPCTiers
					.iter()
					.map(|(Name, Value)| (Name.as_str(), Value.clone()))
					.collect(),
			),
		),

		(
			"Facts",

			Object(vec![
				("Services", Value::from(Graph.Facts.Services as u64)),

				("Consumers", Value::from(Graph.Facts.Consumers as u64)),

				("Channels", Value::from(Graph.Facts.Channels as u64)),

				("Commands", Value::from(Graph.Facts.Commands as u64)),

				("ServicesBySide", CountMap(&Graph.Facts.ServicesBySide)),
			]),
		),
	]);

	let Overlays:Value = Value::Object(
		Graph
			.Overlays
			.iter()
			.map(|(Name, Row)| (Name.clone(), Row.JSON()))
			.collect(),
	);

	let ServicesValue = match Services {
		Some(Outcome) => {
			match &Outcome.Result {
				Some(Result) => {
					Object(vec![
						(
							"Ok",

							Result.get("Ok").cloned().unwrap_or(Value::Null),
						),

						(
							"WarningCount",

							Result
								.get("WarningCount")
								.cloned()
								.unwrap_or(Value::Null),
						),

						(
							"Summary",

							Result
								.get("Summary")
								.cloned()
								.unwrap_or(Value::Null),
						),

						(
							"Unused",

							Result
								.get("Unused")
								.cloned()
								.unwrap_or(Value::Array(Vec::new())),
						),

						(
							"DisabledModules",

							Result
								.get("DisabledModules")
								.cloned()
								.unwrap_or(Value::Array(Vec::new())),
						),

						(
							"MissingWitnessModules",

							Result
								.get("MissingWitnessModules")
								.cloned()
								.unwrap_or(Value::Array(Vec::new())),
						),

						(
							"DisabledImpact",

							Result
								.get("DisabledImpact")
								.cloned()
								.unwrap_or(Value::Array(Vec::new())),
						),
					])
				},

				None => Value::Null,
			}
		},

		None => Value::Null,
	};

	Object(vec![
		(
			"Version",

			Value::String(
				::Generator::KnowledgeDCE::Contract::MachineVersion.to_string(),
			),
		),

		("Summary", Summary),

		("Overlays", Overlays),

		(
			"Profiles",

			Object(
				Profiles
					.iter()
					.map(|(Name, Value)| (Name.as_str(), Value.clone()))
					.collect(),
			),
		),

		(
			"Variants",

			Object(
				Variants
					.iter()
					.map(|(Name, Value)| (Name.as_str(), Value.clone()))
					.collect(),
			),
		),

		("Services", ServicesValue),
	])
}
