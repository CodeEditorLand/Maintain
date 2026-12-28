//! # KnowledgeDCE::Validate: every structural invariant the plan claims
//!
//! ## Contract
//!
//! - `Fn(Graph, Decisions, Plan, Values, Services) -> Vec<Invariant>`: the
//!   seventeen invariants of `knowledge-dce/5`, in the same order and with the
//!   same ids and detail text as the JavaScript machine: `profile-coverage`,
//!   `profile-env-coverage`, `tier-values-allowed`, `tier-table-identity`,
//!   `capability-defines`, `variant-defines`, `shared-define-vocabulary`,
//!   `define-literals-json`, `dispatch-coverage`, `dispatch-pinned-mountain`,
//!   `route-projection`, `host-embedded-derivation`, `summary-profile-tables`,
//!   `variant-overlay-coverage`, `prune-candidates-are-facts`,
//!   `witness-modules-audited`, `service-graph-health`.
//! - `MUST` check the plan it is handed, not only the source decisions, so a
//!   tampered decision is reported (`route-projection`).
//!
//! ## Limits
//!
//! - Reads only; never mutates the plan or decisions. `Services` is `None` when
//!   the service graph stage was skipped.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{
	Decide::{Decision, Decisions},
	Graph::Graph,
	JSON::{Canonical, Literal, Object, StrMap, Strings},
	Services::ServicesOutcome,
	Values::Values,
};

/// One plan invariant result.
#[derive(Clone, Debug)]
pub struct Invariant {

	pub ID:String,

	pub Ok:bool,

	pub Detail:String,
}

impl Invariant {

	pub fn JSON(&self) -> Value {
		Object(vec![
			("ID", Value::String(self.ID.clone())),

			("Ok", Value::Bool(self.Ok)),

			("Detail", Value::String(self.Detail.clone())),
		])
	}
}

/// First five offending entries, joined like the JavaScript detail messages.
fn Sample(Items:&[String]) -> String {

	Items.iter().take(5).cloned().collect::<Vec<String>>().join(", ")
}

/// The JSON text of a plan value, `None` when absent or not a string.
fn Text_Of(Value:Option<&Value>) -> Option<&str> {

	Value.and_then(Value::as_str)
}

/// The string map of a decision's `RouteDispatch`.
fn Dispatch_Of<'a>(Decision:&'a Decision) -> &'a BTreeMap<String, String> {

	&Decision.RouteDispatch
}

/// Validate every structural invariant the plan claims.
pub fn Fn(
	Graph:&Graph,

	Decisions:&Decisions,

	Plan:&Value,

	Values:&Values,

	Services:Option<&ServicesOutcome>,
) -> Vec<Invariant> {

	let mut Invariants:Vec<Invariant> = Vec::new();

	let mut Add = |ID:&str, Passed:bool, Detail:String| {
		Invariants.push(Invariant { ID:ID.to_string(), Ok:Passed, Detail });
	};

	let Plan_Profiles = Plan.get("Profiles").and_then(Value::as_object);

	let Plan_Variants = Plan.get("Variants").and_then(Value::as_object);

	let Plan_Summary = Plan.get("Summary");

	let Plan_Services = Plan.get("Services").filter(|Each| Each.is_object());

	let Profile_Count = Plan_Profiles.map(|Each| Each.len()).unwrap_or(0);

	let All_Count = Decisions.Profiles.len() + Decisions.Variants.len();

	// 1. profile-coverage
	let Coverage = Graph.ProfileNames.iter().all(|Name| {
		Plan_Profiles.map(|Map| Map.contains_key(Name)).unwrap_or(false)
	}) && Profile_Count == Graph.ProfileNames.len();

	Add(
		"profile-coverage",

		Coverage,

		format!(
			"{}/{} profile descriptors have a plan",

			Profile_Count,

			Graph.ProfileNames.len()
		),
	);

	// 2. profile-env-coverage
	let Env_Coverage = Graph
		.ProfileNames
		.iter()
		.all(|Name| Values.ProfileEnvs.contains_key(Name))

		&& Values
			.ProfileEnvs
			.keys()
			.all(|Name| Graph.ProfileNames.contains(Name));

	Add(
		"profile-env-coverage",

		Env_Coverage,

		format!(
			"{} generated profile envs match {} descriptors",

			Values.ProfileEnvs.len(),

			Graph.ProfileNames.len()
		),
	);

	// 3. tier-values-allowed
	let mut Invalid:Vec<(String, String, String)> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		for Each in &Decision.InvalidTiers {
			Invalid.push((
				Name.clone(),

				Each.Capability.clone(),

				Each.Value.clone(),
			));
		}
	}

	for (Name, Variant) in &Decisions.Variants {
		for Each in &Variant.Decision.InvalidTiers {
			Invalid.push((
				Name.clone(),

				Each.Capability.clone(),

				Each.Value.clone(),
			));
		}
	}

	Add(
		"tier-values-allowed",

		Invalid.is_empty(),

		match Invalid.is_empty() {
			true => {
				format!("{All_Count} decisions use only allowed tier values")
			},

			false => {
				format!(
					"invalid: {}",

					Invalid
						.iter()
						.take(5)
						.map(|(Name, Capability, Value)| {
							format!("{Name}:{Capability}={Value}")
						})
						.collect::<Vec<String>>()
						.join(", ")
				)
			},
		},
	);

	// 4. tier-table-identity
	let Table_Identity = Values.TierRows.iter().all(|(Capability, Row)| {
		Row.Key == *Capability
			&& Row.TypeCapability == *Capability
			&& !Row.Allowed.is_empty()

			&& Row.Allowed.contains(&Row.Default)
	});

	Add(
		"tier-table-identity",

		Table_Identity,

		format!(
			"{} Tier.ts rows have Key=Capability=Type and a default inside the allowed union",

			Values.TierRows.len()
		),
	);

	// 5. capability-defines
	let mut Missing_Capability_Defines:Vec<String> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		for Capability in Decision.Tiers.keys() {
			for Define in [
				format!("__LandTier_{Capability}__"),

				format!("import.meta.env.Tier{Capability}"),
			] {
				if !matches!(Decision.Defines.get(&Define), Some(Some(_))) {
					Missing_Capability_Defines.push(format!("{Name}:{Define}"));
				}
			}
		}
	}

	let First_Capabilities = Graph
		.ProfileNames
		.first()
		.and_then(|Name| Decisions.Profiles.get(Name))
		.map(|Decision| Decision.Tiers.len())
		.unwrap_or(0);

	Add(
		"capability-defines",

		Missing_Capability_Defines.is_empty(),

		match Missing_Capability_Defines.is_empty() {
			true => {
				format!(
					"every profile emits __LandTier_<Capability>__ and import.meta.env.Tier<Capability> for all {First_Capabilities} capabilities"
				)
			},

			false => {
				format!("missing: {}", Sample(&Missing_Capability_Defines))
			},
		},
	);

	// 6. variant-defines
	let mut Bad_Variant_Defines:Vec<String> = Vec::new();

	for (Name, Variant) in &Decisions.Variants {
		let Decision = &Variant.Decision;

		let Base = &Decisions.Profiles[&Variant.Profile];

		let Planned = Plan_Variants.and_then(|Map| Map.get(Name));

		let mut Expected_Tiers = Base.Tiers.clone();

		if let Some(Overlay) = Graph.Overlays.get(&Variant.Overlay) {
			for (Capability, Value) in &Overlay.Tiers {
				Expected_Tiers.insert(Capability.clone(), Value.clone());
			}
		}

		if Canonical(&StrMap(&Expected_Tiers))

			!= Canonical(&StrMap(&Decision.Tiers))

		{
			Bad_Variant_Defines.push(format!("{Name}:tiers"));
		}

		let Changed_Tiers:Vec<String> = Planned
			.and_then(|Each| Each.get("ChangedTiers"))
			.and_then(Value::as_object)
			.map(|Map| Map.keys().cloned().collect())
			.unwrap_or_default();

		for Capability in Changed_Tiers {
			let Expected =
				Decision.Tiers.get(&Capability).map(|Each| Literal(Each));

			for Define in [
				format!("__LandTier_{Capability}__"),

				format!("import.meta.env.Tier{Capability}"),
			] {
				let Actual = Planned
					.and_then(|Each| Each.get("Defines"))
					.and_then(|Each| Each.get(&Define))
					.and_then(Value::as_str)
					.map(str::to_string);

				if Actual != Expected {
					Bad_Variant_Defines.push(format!("{Name}:{Define}"));
				}
			}
		}

		let Filtered:BTreeMap<String, String> = Decision
			.Tiers
			.iter()
			.filter(|(Capability, Value)| {
				Base.Tiers.get(*Capability) != Some(*Value)
			})
			.map(|(Capability, Value)| (Capability.clone(), Value.clone()))
			.collect();

		let Planned_Changed = Planned
			.and_then(|Each| Each.get("ChangedTiers"))
			.cloned()
			.unwrap_or_else(|| Value::Object(serde_json::Map::new()));

		if Canonical(&Planned_Changed) != Canonical(&StrMap(&Filtered)) {
			Bad_Variant_Defines.push(format!("{Name}:changed-tiers"));
		}
	}

	Add(
		"variant-defines",

		Bad_Variant_Defines.is_empty(),

		match Bad_Variant_Defines.is_empty() {
			true => {
				format!(
					"{} variants equal profile tiers + overlay delta and carry the changed tier defines",

					Decisions.Variants.len()
				)
			},

			false => format!("bad: {}", Sample(&Bad_Variant_Defines)),
		},
	);

	// 7. shared-define-vocabulary
	let mut Missing_Shared:Vec<String> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		for Row in &Values.DefineTable {
			if !Decision.Defines.contains_key(&Row.Define) {
				Missing_Shared.push(format!("{Name}:{}", Row.Define));
			}
		}
	}

	Add(
		"shared-define-vocabulary",

		Missing_Shared.is_empty() && Values.DefineTable.len() == 11,

		match Missing_Shared.is_empty() {
			true => {
				format!(
					"every decision carries all {} Build::Define::Table rows",

					Values.DefineTable.len()
				)
			},

			false => format!("missing: {}", Sample(&Missing_Shared)),
		},
	);

	// 8. define-literals-json
	let mut Bad_Literals:Vec<String> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		for (Define, Literal) in &Decision.Defines {
			match Literal {
				None => {
					if !Decision.DynamicDefines.contains(Define) {
						Bad_Literals.push(format!("{Name}:{Define}=null"));
					}
				},

				Some(Literal) => {
					if serde_json::from_str::<Value>(Literal).is_err() {
						Bad_Literals.push(format!("{Name}:{Define}"));
					}
				},
			}
		}
	}

	Add(
		"define-literals-json",

		Bad_Literals.is_empty(),

		match Bad_Literals.is_empty() {
			true => "every non-dynamic define is a JSON/JS literal".to_string(),

			false => format!("non-literal: {}", Sample(&Bad_Literals)),
		},
	);

	// 9. dispatch-coverage
	let mut Required_Dispatch:Vec<String> = Values
		.ChannelRouteTier
		.keys()
		.cloned()
		.chain(Values.MountainOwnedRoutes.iter().cloned())
		.collect();

	Required_Dispatch.sort();

	let mut Missing_Dispatch:Vec<String> = Vec::new();

	let mut Bad_Pins:Vec<String> = Vec::new();

	let mut Check_Dispatch = |Name:&str, Dispatch:&BTreeMap<String, String>| {
		for Prefix in &Required_Dispatch {
			if !Dispatch.contains_key(Prefix) {
				Missing_Dispatch.push(format!("{Name}:{Prefix}"));
			}
		}

		for Prefix in &Values.MountainOwnedRoutes {
			let Actual = Dispatch.get(Prefix).map(String::as_str);

			if Actual != Some("Mountain") {
				Bad_Pins.push(format!(
					"{Name}:{Prefix}={}",

					Actual.unwrap_or("undefined")
				));
			}
		}
	};

	for (Name, Decision) in &Decisions.Profiles {
		Check_Dispatch(Name, Dispatch_Of(Decision));
	}

	for (Name, Variant) in &Decisions.Variants {
		Check_Dispatch(Name, Dispatch_Of(&Variant.Decision));
	}

	Add(
		"dispatch-coverage",

		Missing_Dispatch.is_empty(),

		match Missing_Dispatch.is_empty() {
			true => {
				format!(
					"{All_Count} decisions cover all {} mapped + pinned prefixes",

					Required_Dispatch.len()
				)
			},

			false => format!("missing: {}", Sample(&Missing_Dispatch)),
		},
	);

	Add(
		"dispatch-pinned-mountain",

		Bad_Pins.is_empty() && !Values.MountainOwnedRoutes.is_empty(),

		match Bad_Pins.is_empty() {
			true => {
				format!(
					"{} pinned to Mountain in every decision",

					Values.MountainOwnedRoutes.join(", ")
				)
			},

			false => format!("bad pins: {}", Sample(&Bad_Pins)),
		},
	);

	// 11. route-projection
	let mut Bad_Projection:Vec<String> = Vec::new();

	let Check_Projection = |Name:&str,

	                        Decision:&Decision,

	                        Full:bool,

	                        Bad:&mut Vec<String>| {
		let Projected:Value = match Full {
			true => {
				Decision
					.Defines
					.get("__LAND_ROUTE_TIER__")
					.and_then(|Each| Each.as_deref())
					.and_then(|Each| serde_json::from_str(Each).ok())
					.unwrap_or_else(|| Value::Object(serde_json::Map::new()))
			},

			false => Value::Null,
		};

		for (Prefix, Capability) in &Values.ChannelRouteTier {
			let Expected = Decision
				.Tiers
				.get(Capability)
				.map(String::as_str)
				.unwrap_or("Mountain");

			if Full && Text_Of(Projected.get(Prefix)) != Some(Expected) {
				Bad.push(format!("{Name}:{Prefix}"));
			}

			if !Values.MountainOwnedRoutes.contains(Prefix)

				&& Decision.RouteDispatch.get(Prefix).map(String::as_str)

					!= Some(Expected)

			{
				Bad.push(format!("{Name}:{Prefix}:dispatch"));
			}
		}

		if Full {
			let Prefixes:Value = Decision
				.Defines
				.get("__LAND_ROUTE_PREFIXES__")
				.and_then(|Each| Each.as_deref())
				.and_then(|Each| serde_json::from_str(Each).ok())
				.unwrap_or_else(|| Value::Array(Vec::new()));

			if Canonical(&Prefixes)

				!= Canonical(&Strings(&Values.ChannelPrefixes))

			{
				Bad.push(format!("{Name}:prefixes"));
			}
		}
	};

	for (Name, Decision) in &Decisions.Profiles {
		Check_Projection(Name, Decision, true, &mut Bad_Projection);
	}

	for (Name, Variant) in &Decisions.Variants {
		Check_Projection(Name, &Variant.Decision, false, &mut Bad_Projection);
	}

	Add(
		"route-projection",

		Bad_Projection.is_empty(),

		match Bad_Projection.is_empty() {
			true => "__LAND_ROUTE_TIER__ and __LAND_ROUTE_DISPATCH__ equal the capability projection (pins override dispatch only)".to_string(),

			false => format!("mismatch: {}", Sample(&Bad_Projection)),
		},
	);

	// 12. host-embedded-derivation
	let mut Host_Issues:Vec<String> = Vec::new();

	let mut Embedded_True:usize = 0;

	let mut Embedded_False:usize = 0;

	for (Name, Decision) in &Decisions.Profiles {
		let Empty:BTreeMap<String, String> = BTreeMap::new();

		let Env = Values.ProfileEnvs.get(Name).unwrap_or(&Empty);

		let Preset = Env
			.get("LandPreset")
			.cloned()
			.unwrap_or_else(|| Decision.Descriptor.Preset.clone());

		let Embedded_Preset = Preset == "Embedded" || Preset == "Minimal";

		let Product = Env
			.get("Product")
			.cloned()
			.unwrap_or_else(|| Decision.Descriptor.Product.clone());

		let Scheme_Assets = Decision
			.Tiers
			.get("SchemeAssets")
			.cloned()
			.unwrap_or_else(|| "Embedded".to_string());

		let Expected_Host = match () {
			_ if Product == "Server" || Preset == "Remote" => "Tauri-Server",

			_ if Scheme_Assets == "FileSystem" && !Embedded_Preset => "Tauri",

			_ => "Tauri-Embed",
		};

		// Both Tauri hosts embed the frontend (`frontendDist` is the local
		// `../Sky/Target` tree); only Tauri-Server serves a URL.
		let Expected_Embedded = Expected_Host != "Tauri-Server";

		if Decision.Host != Expected_Host
			|| Decision.EmbeddedAssets != Expected_Embedded
		{
			Host_Issues
				.push(format!("{Name}:{}/{}", Decision.Host, Expected_Host));
		}

		match Decision.EmbeddedAssets {
			true => Embedded_True += 1,

			false => Embedded_False += 1,
		}
	}

	Add(
		"host-embedded-derivation",

		Host_Issues.is_empty() && Embedded_True > 0 && Embedded_False > 0,

		match Host_Issues.is_empty() {
			true => {
				format!(
					"{Embedded_True} profiles embed the frontend (host Tauri or Tauri-Embed), {Embedded_False} do not (Tauri-Server URL)"
				)
			},

			false => format!("mismatch: {}", Sample(&Host_Issues)),
		},
	);

	// 13. summary-profile-tables
	let mut Summary_Issues:Vec<String> = Vec::new();

	let Assets_Summary = Plan_Summary
		.and_then(|Each| Each.get("ProfileAssets"))
		.and_then(Value::as_object);

	let IPC_Summary = Plan_Summary
		.and_then(|Each| Each.get("ProfileIPCTiers"))
		.and_then(Value::as_object);

	let Asset_Keys:Vec<String> = Assets_Summary
		.map(|Map| Map.keys().cloned().collect())
		.unwrap_or_default();

	let IPC_Keys:Vec<String> = IPC_Summary
		.map(|Map| Map.keys().cloned().collect())
		.unwrap_or_default();

	if Asset_Keys != Graph.ProfileNames {
		Summary_Issues.push("profile-assets-keys".to_string());
	}

	if IPC_Keys != Graph.ProfileNames {
		Summary_Issues.push("profile-ipc-keys".to_string());
	}

	for (Name, Decision) in &Decisions.Profiles {
		let Expected_Assets = Object(vec![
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
		]);

		let Actual_Assets = Assets_Summary
			.and_then(|Map| Map.get(Name))
			.cloned()
			.unwrap_or(Value::Null);

		if Canonical(&Actual_Assets) != Canonical(&Expected_Assets) {
			Summary_Issues.push(format!("{Name}:assets"));
		}

		let Expected_IPC = super::Plan::IPC_Tiers(Decision);

		let Actual_IPC = IPC_Summary
			.and_then(|Map| Map.get(Name))
			.cloned()
			.unwrap_or(Value::Null);

		if Canonical(&Actual_IPC) != Canonical(&Expected_IPC) {
			Summary_Issues.push(format!("{Name}:ipc"));
		}
	}

	Add(
		"summary-profile-tables",

		Summary_Issues.is_empty(),

		match Summary_Issues.is_empty() {
			true => {
				format!(
					"Summary.ProfileAssets and Summary.ProfileIPCTiers cover all {} profiles and equal the profile decisions",

					Graph.ProfileNames.len()
				)
			},

			false => format!("mismatch: {}", Sample(&Summary_Issues)),
		},
	);

	// 14. variant-overlay-coverage
	let Expected_Variants:Vec<String> = Graph
		.ProfileNames
		.iter()
		.flat_map(|Name| {
			Graph
				.TierChangingOverlays
				.iter()
				.map(move |Overlay| format!("{Name}+{Overlay}"))
		})
		.collect();

	let Missing_Variants:Vec<String> = Expected_Variants
		.iter()
		.filter(|Key| !Decisions.Variants.contains_key(*Key))
		.cloned()
		.collect();

	Add(
		"variant-overlay-coverage",

		Missing_Variants.is_empty() && !Graph.TierChangingOverlays.is_empty(),

		match Missing_Variants.is_empty() {
			true => {
				format!(
					"{} profile x overlay variants ({})",

					Expected_Variants.len(),

					Graph.TierChangingOverlays.join(", ")
				)
			},

			false => format!("missing: {}", Sample(&Missing_Variants)),
		},
	);

	// 15. prune-candidates-are-facts
	let Fact_IDs:BTreeSet<String> =
		Graph.Facts.ServiceIDs.iter().cloned().collect();

	let mut Bad_Candidates:Vec<String> = Vec::new();

	if let Some(Services_Value) = Plan_Services {
		if let Some(Unused) =
			Services_Value.get("Unused").and_then(Value::as_array)

		{
			for Candidate in Unused {
				if let Some(ID) = Candidate.get("id").and_then(Value::as_str) {
					if !Fact_IDs.contains(ID) {
						Bad_Candidates.push(ID.to_string());
					}
				}
			}
		}
	}

	let Unused_Count = Plan_Services
		.and_then(|Each| Each.get("Unused"))
		.and_then(Value::as_array)
		.map(Vec::len)
		.unwrap_or(0);

	Add(
		"prune-candidates-are-facts",

		Bad_Candidates.is_empty(),

		match Bad_Candidates.is_empty() {
			true => {
				format!("{Unused_Count} prune candidates are service facts")
			},

			false => {
				let mut Seen:BTreeSet<String> = BTreeSet::new();

				let Unique:Vec<String> = Bad_Candidates
					.into_iter()
					.filter(|Each| Seen.insert(Each.clone()))
					.collect();

				format!("unknown: {}", Sample(&Unique))
			},
		},
	);

	// 16. witness-modules-audited
	let Missing_Witness:Vec<String> = Plan_Services
		.and_then(|Each| Each.get("MissingWitnessModules"))
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	let Disabled_Count = Plan_Services
		.and_then(|Each| Each.get("DisabledModules"))
		.and_then(Value::as_array)
		.map(Vec::len)
		.unwrap_or(0);

	Add(
		"witness-modules-audited",

		true,

		match Missing_Witness.is_empty() {
			true => {
				format!(
					"{Disabled_Count} Disable::Witness modules exist in the vendored editor source"
				)
			},

			false => {
				format!(
					"stale Disable::Witness entries (differential evidence only, outside this plan): {}",

					Missing_Witness.join(", ")
				)
			},
		},
	);

	// 17. service-graph-health
	let (Health_Ok, Health_Detail) = match Services {
		Some(Outcome) => {
			match &Outcome.Error {
				Some(Error) => {
					(
						false,

						format!(
							"ServiceGraph unavailable: {}",

							Error.split('\n').next().unwrap_or("")
						),
					)
				},

				None => {
					match &Outcome.Result {
						Some(Result) => {
							let Ok_Flag = Result
								.get("Ok")
								.and_then(Value::as_bool)
								.unwrap_or(false);

							let Errors = Result
								.get("Errors")
								.and_then(Value::as_array)
								.map(Vec::len)
								.unwrap_or(0);

							let Warnings = Result
								.get("WarningCount")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							let Unused = Result
								.get("Unused")
								.and_then(Value::as_array)
								.map(Vec::len)
								.unwrap_or(0);

							(
								Ok_Flag,

								format!(
									"{} ({Errors} errors, {Warnings} warnings, {Unused} zero-dependent services)",

									match Ok_Flag {
										true => "PASS",

										false => "FAIL",
									}
								),
							)
						},

						None => {
							(
								true,

								"service graph skipped (--NoServices)"
									.to_string(),
							)
						},
					}
				},
			}
		},

		None => (true, "service graph skipped (--NoServices)".to_string()),
	};

	Add("service-graph-health", Health_Ok, Health_Detail);

	Invariants
}
