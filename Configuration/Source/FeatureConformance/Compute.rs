//! # FeatureConformance::Compute: join FeatureCore facts into the matrix
//!
//! ## Contract
//!
//! - `Fn(&Facts::Struct) -> Result<Matrix, String>`: pure projection. Every
//!   registry feature and capability gets one assignment per profile and 16
//!   aggregated cells (2 plans x 8 flavors); every unavailable cell gets an
//!   explicit omission policy; every feature/capability x flavor gets a
//!   Legacy/Reactor parity row; the fresh matrix is diffed against the accepted
//!   baseline; fork findings, hook coverage, requirement closure and capability
//!   validity become typed findings; `Validate::Invariants` computes the
//!   invariant rows.
//! - `Digest_Of(&Matrix)`: SHA-256 of the compact JSON with `Digest` cleared
//!   through `Hosted::Digest::Bytes`.
//!
//! ## Limits
//!
//! - Pure over the facts; no file reads and no writes.
//! - The only classification decisions are the omission policy, the parity
//!   status and the baseline diff; availability, strategy and reachability come
//!   from FeatureCore snapshots unchanged.

use std::collections::{BTreeMap, BTreeSet};

use super::{
	Contract,
	Facts,
	Model::{
		AssignmentRow,
		CapabilityRow,
		CellRow,
		CountsRow,
		FeatureRow,
		FindingRow,
		Flavor,
		Matrix,
		OmissionRow,
		ParityRow,
		Plan,
		ProfileAssignment,
		ProfileRow,
		RegressionRow,
		Schema,
	},
	Validate,
};

/// SHA-256 of the compact matrix JSON with `Digest` cleared.
///
/// # Errors
///
/// Returns a message when the matrix cannot be serialised.
pub fn Digest_Of(Matrix:&Matrix) -> Result<String, String> {

	let mut Copy = Matrix.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature conformance digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Whether one availability label counts as available.
pub fn Is_Available(Availability:&str) -> bool {

	!matches!(Availability, "Unavailable" | "Unclassified" | "")
}

/// The availability label of an enabled non-reactor strategy (mirrors the
/// FeatureCore snapshot vocabulary for capability rows, which have no
/// per-profile availability field of their own).
pub fn Strategy_Availability(Strategy:&str) -> String {

	match Strategy {
		"upstream-typescript-shim" => String::from("UpstreamShim"),

		"rust-native-host-boundary"
		| "rust-native-performance"
		| "tauri-command"
		| "os" => String::from("Native"),

		"cocoon" => String::from("Cocoon"),

		"extension" => String::from("Extension"),

		_ => String::from("Unclassified"),
	}
}

fn Finding(
	Out:&mut Vec<FindingRow>,

	Severity:&str,

	Code:&str,

	Message:String,

	Subject:String,
) {

	Out.push(FindingRow {
		Severity:Severity.to_string(),
		Code:Code.to_string(),
		Message,
		Subject,
	});
}

fn Join(Distinct:&BTreeSet<String>) -> String {

	Distinct.iter().cloned().collect::<Vec<_>>().join("+")
}

/// Per-profile feature availability inputs for one profile.
struct FeatureState {

	Assignment:AssignmentRow,

	Reachable:bool,

	Enabled:bool,
}

/// Project the conformance matrix from the canonical facts.
///
/// # Errors
///
/// Returns a message when a profile flavor cannot be classified or the digest
/// cannot be computed.
pub fn Fn(Source:&Facts::Struct) -> Result<Matrix, String> {

	let mut Findings:Vec<FindingRow> = Vec::new();

	for Each in &Source.ForkFindings {
		Finding(
			&mut Findings,

			&Each.Severity,

			&Each.Code,

			Each.Message.clone(),

			Each.Subject.clone(),
		);
	}

	// --- Registry keys ------------------------------------------------------
	let mut IdCounts:BTreeMap<&str, usize> = BTreeMap::new();

	for Row in &Source.Features {
		*IdCounts.entry(Row.ID.as_str()).or_insert(0) += 1;
	}

	let FeatureKeys:Vec<String> = Source
		.Features
		.iter()
		.map(|Row| {
			let Duplicated =
				IdCounts.get(Row.ID.as_str()).copied().unwrap_or(0) > 1;

			Facts::Feature_Key(&Row.Owner, &Row.ID, Duplicated)
		})
		.collect();

	let mut Seen_Keys:BTreeSet<&str> = BTreeSet::new();

	for Key in &FeatureKeys {
		if !Seen_Keys.insert(Key.as_str()) {
			Finding(
				&mut Findings,

				"Error",

				"duplicate-feature-row",

				format!("FeatureCore declares `{Key}` more than once"),

				Key.clone(),
			);
		}
	}

	let CapabilityKeys:Vec<String> =
		Source.Capabilities.iter().map(|Row| Row.ID.clone()).collect();

	let mut Seen_Capabilities:BTreeSet<&str> = BTreeSet::new();

	for Row in &Source.Capabilities {
		if Row.ID != format!("Tier.{}", Row.Name) {
			Finding(
				&mut Findings,

				"Error",

				"capability-id-mismatch",

				format!(
					"capability `{}` has ID `{}`; expected `Tier.{}`",

					Row.Name, Row.ID, Row.Name
				),

				Row.ID.clone(),
			);
		}

		if !Seen_Capabilities.insert(Row.ID.as_str()) {
			Finding(
				&mut Findings,

				"Error",

				"duplicate-capability",

				format!("capability `{}` is declared more than once", Row.ID),

				Row.ID.clone(),
			);
		}

		if !Row.Values.iter().any(|Each| Each == &Row.Default) {
			Finding(
				&mut Findings,

				"Error",

				"capability-default-invalid",

				format!(
					"capability `{}` default `{}` is not one of its allowed values",

					Row.Name, Row.Default
				),

				Row.ID.clone(),
			);
		}

		if Row.TestHooks.is_empty() {
			Finding(
				&mut Findings,

				"Error",

				"test-hook-missing",

				format!(
					"capability `{}` declares no conformance test hook",

					Row.Name
				),

				Row.ID.clone(),
			);
		}

		if Row.Strategy.is_empty() {
			Finding(
				&mut Findings,

				"Error",

				"strategy-missing",

				format!("capability `{}` declares no strategy", Row.Name),

				Row.ID.clone(),
			);
		}
	}

	for (Index, Row) in Source.Features.iter().enumerate() {
		if Row.TestHooks.is_empty() {
			Finding(
				&mut Findings,

				"Error",

				"test-hook-missing",

				format!(
					"feature `{}` declares no conformance test hook",

					Row.ID
				),

				FeatureKeys[Index].clone(),
			);
		}

		if Row.Strategy.is_empty() {
			Finding(
				&mut Findings,

				"Error",

				"strategy-missing",

				format!("feature `{}` declares no strategy", Row.ID),

				FeatureKeys[Index].clone(),
			);
		}
	}

	// --- Profiles -----------------------------------------------------------
	let mut Snapshots:Vec<&Facts::Snapshot> = Source.Snapshots.iter().collect();

	Snapshots.sort_by(|Left, Right| Left.Profile.cmp(&Right.Profile));

	let mut Seen_Profiles:BTreeSet<&str> = BTreeSet::new();

	for Snapshot in &Snapshots {
		if !Seen_Profiles.insert(Snapshot.Profile.as_str()) {
			Finding(
				&mut Findings,

				"Error",

				"duplicate-profile",

				format!(
					"profile `{}` is resolved more than once",

					Snapshot.Profile
				),

				Snapshot.Profile.clone(),
			);
		}
	}

	// --- Assignments --------------------------------------------------------
	let mut Profiles:Vec<ProfileRow> = Vec::new();

	let mut Assignments:Vec<ProfileAssignment> = Vec::new();

	// (Profile, Key) -> FeatureState
	let mut FeatureStates:BTreeMap<(String, String), FeatureState> =
		BTreeMap::new();

	// (Profile, CapabilityKey) -> AssignmentRow
	let mut CapabilityStates:BTreeMap<(String, String), AssignmentRow> =
		BTreeMap::new();

	for Snapshot in &Snapshots {
		let Plan = if Snapshot.Reactor { Plan::Reactor } else { Plan::Legacy };

		let Flavor = super::Flavor::Classify(
			&Snapshot.Shell,

			&Snapshot.Workbench,

			&Snapshot.ExtensionHost,
		)
		.map_err(|Cause| format!("profile `{}`: {Cause}", Snapshot.Profile))?;

		let mut FeatureMap:BTreeMap<String, AssignmentRow> = BTreeMap::new();

		for (Index, Row) in Snapshot.Features.iter().enumerate() {
			let Key = FeatureKeys[Index].clone();

			let Registry = &Source.Features[Index];

			let Selection = if Row.Enabled {
				match Registry.Policy.as_str() {
					"OptIn" | "BuildOnly" => Contract::Selection_OptIn,

					_ => Contract::Selection_Default,
				}
			} else if Row.Reachable {
				Contract::Selection_OptIn
			} else {
				Contract::Selection_Unavailable
			};

			let Availability = if Row.Availability.is_empty() {
				Contract::Availability_Unclassified.to_string()
			} else {
				Row.Availability.clone()
			};

			let Assignment = AssignmentRow {
				Availability:Availability.clone(),

				Strategy:Row.Strategy.clone(),

				Selection:Selection.to_string(),
			};

			if Selection == Contract::Selection_Unclassified {
				Finding(
					&mut Findings,

					"Error",

					"unclassified-selection",

					format!(
						"profile `{}` feature `{Key}` has no selection classification",

						Snapshot.Profile
					),

					format!("{}:{Key}", Snapshot.Profile),
				);
			}

			if Is_Available(&Availability) && Assignment.Strategy.is_empty() {
				Finding(
					&mut Findings,

					"Error",

					"strategy-missing",

					format!(
						"profile `{}` feature `{Key}` is available without a strategy",

						Snapshot.Profile
					),

					format!("{}:{Key}", Snapshot.Profile),
				);
			}

			FeatureMap.insert(Key.clone(), Assignment.clone());

			FeatureStates.insert(
				(Snapshot.Profile.clone(), Key),

				FeatureState {
					Assignment,
					Reachable:Row.Reachable,
					Enabled:Row.Enabled,
				},
			);
		}

		let mut CapabilityMap:BTreeMap<String, AssignmentRow> = BTreeMap::new();

		for Capability in &Source.Capabilities {
			let Key = Capability.ID.clone();

			let Value = Snapshot
				.Capabilities
				.get(&Capability.Name)
				.cloned()
				.unwrap_or_default();

			let Valid = !Value.is_empty()

				&& Capability.Values.iter().any(|Each| Each == &Value);

			if !Value.is_empty() && !Valid {
				Finding(
					&mut Findings,

					"Error",

					"invalid-capability-value",

					format!(
						"profile `{}` capability `{}` value `{Value}` is not one of [{}]",

						Snapshot.Profile,

						Capability.Name,

						Capability.Values.join(",")
					),

					format!("{}:{}", Snapshot.Profile, Capability.ID),
				);
			}

			let Assignment = if Valid {
				AssignmentRow {
					Availability:Strategy_Availability(&Capability.Strategy),

					Strategy:Capability.Strategy.clone(),

					Selection:Contract::Selection_Default.to_string(),
				}
			} else {
				AssignmentRow {
					Availability:Contract::Availability_Unavailable.to_string(),

					Strategy:Capability.Strategy.clone(),

					Selection:Contract::Selection_Unavailable.to_string(),
				}
			};

			CapabilityMap.insert(Key.clone(), Assignment.clone());

			CapabilityStates
				.insert((Snapshot.Profile.clone(), Key), Assignment);
		}

		// Orphan Cargo features: a profile composes a Cargo feature the
		// canonical registry does not classify.
		for Cargo in &Snapshot.CargoFeatures {
			let Known = Source.Features.iter().any(|Row| &Row.ID == Cargo);

			if !Known {
				Finding(
					&mut Findings,

					"Error",

					"orphan-cargo-feature",

					format!(
						"profile `{}` composes Cargo feature `{Cargo}` which FeatureCore::Registry does not classify",

						Snapshot.Profile
					),

					format!("{}:{Cargo}", Snapshot.Profile),
				);
			}
		}

		// Conformance hooks: every enabled feature carries a non-empty hook
		// family with the same availability.
		for (Index, Row) in Snapshot.Features.iter().enumerate() {
			if !Row.Enabled {
				continue;
			}

			let Registry = &Source.Features[Index];

			let Hook =
				Snapshot.Hooks.iter().find(|Each| Each.Feature == Registry.ID);

			match Hook {
				None => {
					Finding(
						&mut Findings,

						"Error",

						"conformance-hook-missing",

						format!(
							"profile `{}` enables `{}` without a conformance hook",

							Snapshot.Profile, Registry.ID
						),

						format!("{}:{}", Snapshot.Profile, Registry.ID),
					)
				},

				Some(Hook) => {
					if Hook.Family.is_empty() {
						Finding(
							&mut Findings,

							"Error",

							"conformance-hook-empty",

							format!(
								"profile `{}` feature `{}` hook family is empty",

								Snapshot.Profile, Registry.ID
							),

							format!("{}:{}", Snapshot.Profile, Registry.ID),
						);
					}

					if Hook.Availability != Row.Availability {
						Finding(
							&mut Findings,

							"Error",

							"hook-availability-drift",

							format!(
								"profile `{}` feature `{}` hook availability `{}` differs from snapshot `{}`",

								Snapshot.Profile,

								Registry.ID,

								Hook.Availability,

								Row.Availability
							),

							format!("{}:{}", Snapshot.Profile, Registry.ID),
						);
					}
				},
			}
		}

		let AvailableFeatures = FeatureMap
			.values()
			.filter(|Each| Is_Available(&Each.Availability))
			.count();

		let AvailableCapabilities = CapabilityMap
			.values()
			.filter(|Each| Is_Available(&Each.Availability))
			.count();

		Profiles.push(ProfileRow {
			Name:Snapshot.Profile.clone(),
			Base:Snapshot.Base.clone(),
			Plan,
			Flavor,
			CargoProfile:Snapshot.CargoProfile.clone(),
			Shell:Snapshot.Shell.clone(),
			Workbench:Snapshot.Workbench.clone(),
			ExtensionHost:Snapshot.ExtensionHost.clone(),
			Transport:Snapshot.Transport.clone(),
			Features:Snapshot.CargoFeatures.clone(),
			Tiers:Snapshot.Capabilities.clone(),
			AvailableFeatures,
			TotalFeatures:Source.Features.len(),
			AvailableCapabilities,
			TotalCapabilities:Source.Capabilities.len(),
		});

		Assignments.push(ProfileAssignment {
			Profile:Snapshot.Profile.clone(),
			Plan,
			Flavor,
			Features:FeatureMap,
			Capabilities:CapabilityMap,
		});
	}

	// --- Requirement closure ------------------------------------------------
	let mut Requirement_Features:BTreeMap<String, Vec<String>> =
		BTreeMap::new();

	for (Index, Row) in Source.Features.iter().enumerate() {
		let Key = FeatureKeys[Index].clone();

		Requirement_Features
			.entry(Row.ID.clone())
			.or_default()
			.push(Key.clone());

		Requirement_Features.entry(Key.clone()).or_default().push(Key);
	}

	let mut Requirement_Capabilities:BTreeMap<String, Vec<String>> =
		BTreeMap::new();

	for Row in &Source.Capabilities {
		Requirement_Capabilities
			.entry(Row.ID.clone())
			.or_default()
			.push(Row.ID.clone());

		Requirement_Capabilities
			.entry(Row.Name.clone())
			.or_default()
			.push(Row.ID.clone());
	}

	let Known_Requirement = |Requirement:&str| -> bool {
		Requirement_Features.contains_key(Requirement)

			|| Requirement_Capabilities.contains_key(Requirement)
	};

	for (Index, Row) in Source.Features.iter().enumerate() {
		for Requirement in &Row.Requires {
			if !Known_Requirement(Requirement) {
				Finding(
					&mut Findings,

					"Error",

					"unknown-requirement",

					format!(
						"feature `{}` requires `{Requirement}`, which is neither a feature nor a capability",

						Row.ID
					),

					FeatureKeys[Index].clone(),
				);
			}
		}
	}

	for Snapshot in &Snapshots {
		for (Index, Row) in Snapshot.Features.iter().enumerate() {
			if !Row.Enabled {
				continue;
			}

			let Registry = &Source.Features[Index];

			for Requirement in &Registry.Requires {
				let mut Satisfied:Option<bool> = None;

				if let Some(Keys) = Requirement_Features.get(Requirement) {
					// A required feature is satisfied when it is compiled
					// (Enabled), even if its route branch is inactive for this
					// flavor: `FeatureCore` requires the five route gates to
					// compile, not every branch to be active.
					Satisfied = Some(Keys.iter().any(|Key| {
						FeatureStates
							.get(&(Snapshot.Profile.clone(), Key.clone()))
							.map(|State| {
								State.Enabled
									|| Is_Available(
										&State.Assignment.Availability,
									)
							})
							.unwrap_or(false)
					}));
				} else if let Some(Keys) =
					Requirement_Capabilities.get(Requirement)

				{
					Satisfied = Some(Keys.iter().any(|Key| {
						CapabilityStates
							.get(&(Snapshot.Profile.clone(), Key.clone()))
							.map(|State| Is_Available(&State.Availability))
							.unwrap_or(false)
					}));
				}

				if Satisfied == Some(false) {
					Finding(
						&mut Findings,

						"Error",

						"requirement-unavailable",

						format!(
							"profile `{}` enables `{}` but required `{Requirement}` is unavailable",

							Snapshot.Profile, Registry.ID
						),

						format!(
							"{}:{}->{Requirement}",

							Snapshot.Profile, FeatureKeys[Index]
						),
					);
				}
			}
		}
	}

	// --- Feature rows and cells ---------------------------------------------
	let mut Features:Vec<FeatureRow> = Vec::new();

	let mut Omissions:Vec<OmissionRow> = Vec::new();

	let mut Parity:Vec<ParityRow> = Vec::new();

	for (Index, Registry) in Source.Features.iter().enumerate() {
		let Key = FeatureKeys[Index].clone();

		let mut Cells:Vec<CellRow> = Vec::new();

		for Plan in Plan::All() {
			for Flavor in Flavor::All() {
				let Members:Vec<&str> = Profiles
					.iter()
					.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
					.map(|Each| Each.Name.as_str())
					.collect();

				let Total = Members.len();

				let mut Available:Vec<&AssignmentRow> = Vec::new();

				let mut Missing:Vec<String> = Vec::new();

				let mut Any_Reachable = false;

				for Name in &Members {
					match FeatureStates.get(&((*Name).to_string(), Key.clone()))

					{
						Some(State) => {
							if Is_Available(&State.Assignment.Availability) {
								Available.push(&State.Assignment);
							} else {
								Missing.push((*Name).to_string());
							}

							// Reachable but not enabled is an opt-in that this
							// profile did not select. An enabled feature whose
							// route branch is inactive is compiled but not
							// applicable to the flavor (handled as Route
							// NotApplicable below), not an opt-in.
							if State.Reachable && !State.Enabled {
								Any_Reachable = true;
							}
						},

						None => {
							Missing.push((*Name).to_string());
						},
					}
				}

				let Available_Count = Available.len();

				let (Availability, Strategy, Selection) =
					if Available_Count == 0 {
						(
							Contract::Availability_Unavailable.to_string(),

							Registry.Strategy.clone(),

							Contract::Selection_Unavailable.to_string(),
						)
					} else {
						let Availabilities:BTreeSet<String> = Available
							.iter()
							.map(|Each| Each.Availability.clone())
							.collect();

						let Strategies:BTreeSet<String> = Available
							.iter()
							.map(|Each| Each.Strategy.clone())
							.collect();

						let Selections:BTreeSet<String> = Available
							.iter()
							.map(|Each| Each.Selection.clone())
							.collect();

						let Selection = if Selections.len() == 1
							&& Selections.contains(Contract::Selection_Default)

						{
							Contract::Selection_Default.to_string()
						} else if Selections.len() == 1
							&& Selections.contains(Contract::Selection_OptIn)

						{
							Contract::Selection_OptIn.to_string()
						} else {
							Contract::Selection_Mixed.to_string()
						};

						(Join(&Availabilities), Join(&Strategies), Selection)
					};

				let (Policy, Reason) = if Available_Count > 0 {
					(
						Registry.Policy.clone(),

						format!("{Available_Count}/{Total} profiles available"),
					)
				} else {
					Omission_Policy(
						Registry,

						Plan,

						Total,

						Any_Reachable,

						Key.as_str(),
					)
				};

				let Cell = CellRow {
					Plan,

					Flavor,

					Availability,

					Strategy,

					Selection,

					Policy:Policy.clone(),

					Reason:Reason.clone(),

					Profiles:Total,

					Available:Available_Count,

					MissingProfiles:if Available_Count == 0 {
						Vec::new()
					} else {
						Missing
					},
				};

				if Available_Count == 0 {
					Omissions.push(OmissionRow {
						Kind:String::from("Feature"),
						ID:Key.clone(),
						Plan,
						Flavor,
						Policy:Policy.clone(),
						Reason:Reason.clone(),
						Profiles:Total,
					});

					match Policy.as_str() {
						Contract::Omission_DeclaredUnavailable => {
							Finding(
								&mut Findings,

								"Error",

								"declared-unavailable",

								format!(
									"feature `{Key}` is {Policy} in {} / {}: {Reason}",

									Plan.Label(),

									Flavor.Label()
								),

								format!(
									"Feature:{Key}:{}:{}",

									Plan.Label(),

									Flavor.Label()
								),
							)
						},

						Contract::Omission_Unclassified => {
							Finding(
								&mut Findings,

								"Error",

								"unclassified-omission",

								format!(
									"feature `{Key}` has no omission classification in {} / {}: {Reason}",

									Plan.Label(),

									Flavor.Label()
								),

								format!(
									"Feature:{Key}:{}:{}",

									Plan.Label(),

									Flavor.Label()
								),
							)
						},

						Other => {
							if !Contract::Accepted_Omissions.contains(&Other) {
								Finding(
									&mut Findings,

									"Error",

									"unknown-omission-policy",

									format!(
										"feature `{Key}` uses unknown omission policy `{Other}` in {} / {}",

										Plan.Label(),

										Flavor.Label()
									),

									format!(
										"Feature:{Key}:{}:{}",

										Plan.Label(),

										Flavor.Label()
									),
								);
							}
						},
					}
				}

				Cells.push(Cell);
			}
		}

		let Legacy = |Flavor:Flavor| -> &CellRow {
			Cells
				.iter()
				.find(|Each| Each.Plan == Plan::Legacy && Each.Flavor == Flavor)
				.expect("every feature has 16 cells")
		};

		let Reactor = |Flavor:Flavor| -> &CellRow {
			Cells
				.iter()
				.find(|Each| {
					Each.Plan == Plan::Reactor && Each.Flavor == Flavor
				})
				.expect("every feature has 16 cells")
		};

		for Flavor in Flavor::All() {
			let Parity_Row = Parity_Of(
				"Feature",

				&Key,

				Flavor,

				Legacy(Flavor),

				Reactor(Flavor),

				&Registry.Policy,
			);

			Parity.push(Parity_Row);
		}

		Features.push(FeatureRow {
			Key:Key.clone(),
			ID:Registry.ID.clone(),
			Owner:Registry.Owner.clone(),
			Strategy:Registry.Strategy.clone(),
			Policy:Registry.Policy.clone(),
			Requires:Registry.Requires.clone(),
			Cells,
		});
	}

	// --- Capability rows and cells ------------------------------------------
	let mut Capabilities:Vec<CapabilityRow> = Vec::new();

	for Registry in &Source.Capabilities {
		let Key = Registry.ID.clone();

		let mut Cells:Vec<CellRow> = Vec::new();

		for Plan in Plan::All() {
			for Flavor in Flavor::All() {
				let Members:Vec<&str> = Profiles
					.iter()
					.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
					.map(|Each| Each.Name.as_str())
					.collect();

				let Total = Members.len();

				let mut Available:Vec<&AssignmentRow> = Vec::new();

				let mut Missing:Vec<String> = Vec::new();

				for Name in &Members {
					match CapabilityStates
						.get(&((*Name).to_string(), Key.clone()))

					{
						Some(Assignment) => {
							if Is_Available(&Assignment.Availability) {
								Available.push(Assignment);
							} else {
								Missing.push((*Name).to_string());
							}
						},

						None => Missing.push((*Name).to_string()),
					}
				}

				let Available_Count = Available.len();

				let (Availability, Strategy, Selection) =
					if Available_Count == 0 {
						(
							Contract::Availability_Unavailable.to_string(),

							Registry.Strategy.clone(),

							Contract::Selection_Unavailable.to_string(),
						)
					} else {
						let Availabilities:BTreeSet<String> = Available
							.iter()
							.map(|Each| Each.Availability.clone())
							.collect();

						let Strategies:BTreeSet<String> = Available
							.iter()
							.map(|Each| Each.Strategy.clone())
							.collect();

						(
							Join(&Availabilities),

							Join(&Strategies),

							Contract::Selection_Default.to_string(),
						)
					};

				let (Policy, Reason) = if Available_Count > 0 {
					(
						String::from("Default"),

						format!(
							"{Available_Count}/{Total} profiles configured"
						),
					)
				} else if Total == 0 {
					(
						Contract::Omission_NotApplicable.to_string(),

						String::from("no profiles in this plan/flavor"),
					)
				} else {
					(
						Contract::Omission_DeclaredUnavailable.to_string(),

						format!(
							"capability tier value missing or invalid in all {Total} profiles of this plan/flavor"
						),
					)
				};

				if Available_Count == 0 {
					Omissions.push(OmissionRow {
						Kind:String::from("Capability"),
						ID:Key.clone(),
						Plan,
						Flavor,
						Policy:Policy.clone(),
						Reason:Reason.clone(),
						Profiles:Total,
					});

					if Policy == Contract::Omission_DeclaredUnavailable {
						Finding(
							&mut Findings,

							"Error",

							"declared-unavailable",

							format!(
								"capability `{Key}` is DeclaredUnavailable in {} / {}: {Reason}",

								Plan.Label(),

								Flavor.Label()
							),

							format!(
								"Capability:{Key}:{}:{}",

								Plan.Label(),

								Flavor.Label()
							),
						);
					}
				}

				Cells.push(CellRow {
					Plan,
					Flavor,
					Availability,
					Strategy,
					Selection,
					Policy,
					Reason,
					Profiles:Total,
					Available:Available_Count,
					MissingProfiles:if Available_Count == 0 {
						Vec::new()
					} else {
						Missing
					},
				});
			}
		}

		for Flavor in Flavor::All() {
			let Legacy = Cells
				.iter()
				.find(|Each| Each.Plan == Plan::Legacy && Each.Flavor == Flavor)
				.expect("every capability has 16 cells");

			let Reactor = Cells
				.iter()
				.find(|Each| {
					Each.Plan == Plan::Reactor && Each.Flavor == Flavor
				})
				.expect("every capability has 16 cells");

			Parity.push(Parity_Of(
				"Capability",

				&Key,

				Flavor,

				Legacy,

				Reactor,

				"Default",
			));
		}

		Capabilities.push(CapabilityRow {
			Key:Key.clone(),
			ID:Registry.ID.clone(),
			Name:Registry.Name.clone(),
			Default:Registry.Default.clone(),
			Values:Registry.Values.clone(),
			Strategy:Registry.Strategy.clone(),
			Cells,
		});
	}

	// Parity findings for the error statuses.
	for Row in &Parity {
		let Code = match Row.Status.as_str() {
			Contract::Parity_ReactorDropped => Some("parity-reactor-dropped"),

			Contract::Parity_LegacyDropped => Some("parity-legacy-dropped"),

			Contract::Parity_DeclaredUnavailable => {
				Some("parity-declared-unavailable")
			},

			Contract::Parity_Unclassified => Some("parity-unclassified"),

			_ => None,
		};

		if let Some(Code) = Code {
			Finding(
				&mut Findings,

				"Error",

				Code,

				format!(
					"{} `{}` {} parity is {} (Legacy={}, Reactor={}, policy={})",

					Row.Kind,

					Row.ID,

					Row.Flavor.Label(),

					Row.Status,

					Row.Legacy,

					Row.Reactor,

					Row.Policy
				),

				format!("{}:{}:{}", Row.Kind, Row.ID, Row.Flavor.Label()),
			);
		}
	}

	// --- Baseline diff ------------------------------------------------------
	let mut Matrix = Matrix {
		Schema:Schema.to_string(),

		Domain:Contract::DomainID.to_string(),

		Version:Contract::Version.to_string(),

		Profiles,

		Features,

		Capabilities,

		Assignments,

		Omissions,

		Parity,

		Regressions:Vec::new(),

		Invariants:Vec::new(),

		Findings:Vec::new(),

		Counts:CountsRow {
			Profiles:0,

			Features:0,

			Capabilities:0,

			Cells:0,

			Assignments:0,

			Available:0,

			Unavailable:0,

			Default:0,

			OptIn:0,

			Omissions:0,

			Unclassified:0,

			Regressions:0,

			Errors:0,

			Warnings:0,
		},

		Digest:String::new(),
	};

	if let Some(Accepted) = &Source.Baseline {
		Matrix.Regressions = super::Baseline::Diff(Accepted, &Matrix);

		for Regression in &Matrix.Regressions {
			let Severity = match Regression.Status.as_str() {
				Contract::Regression_StrategyChanged => "Warning",

				_ => "Error",
			};

			let Code = format!(
				"regression-{}",

				Regression
					.Status
					.chars()
					.flat_map(|Each| {
						if Each.is_uppercase() {
							vec!['-', Each.to_ascii_lowercase()]
						} else {
							vec![Each]
						}
					})
					.collect::<String>()
					.trim_start_matches('-')
			);

			Finding(
				&mut Findings,

				Severity,

				&Code,

				Regression.Reason.clone(),

				format!(
					"{}:{}:{}:{}",

					Regression.Kind,

					Regression.ID,

					Regression.Plan.Label(),

					Regression.Flavor.Label()
				),
			);
		}
	}

	// Sort and deduplicate findings deterministically.
	Findings.sort_by(|Left, Right| {
		let Rank = |Severity:&str| {
			match Severity {
				"Error" => 0u8,

				"Warning" => 1,

				_ => 2,
			}
		};

		(
			Rank(&Left.Severity),

			Left.Code.as_str(),

			Left.Subject.as_str(),

			Left.Message.as_str(),
		)
			.cmp(&(
				Rank(&Right.Severity),

				Right.Code.as_str(),

				Right.Subject.as_str(),

				Right.Message.as_str(),
			))
	});

	Findings.dedup();

	Matrix.Findings = Findings;

	Matrix.Invariants =
		Validate::Invariants(&Matrix, Source.Baseline.is_some());

	// --- Counts -------------------------------------------------------------
	let mut Available_Assignments = 0usize;

	let mut Default_Assignments = 0usize;

	let mut OptIn_Assignments = 0usize;

	for Assignment in &Matrix.Assignments {
		for Row in
			Assignment.Features.values().chain(Assignment.Capabilities.values())

		{
			if Is_Available(&Row.Availability) {
				Available_Assignments += 1;

				match Row.Selection.as_str() {
					Contract::Selection_Default => Default_Assignments += 1,

					Contract::Selection_OptIn => OptIn_Assignments += 1,

					_ => {},
				}
			}
		}
	}

	let Cells =
		Matrix.Features.iter().map(|Each| Each.Cells.len()).sum::<usize>()

			+ Matrix
				.Capabilities
				.iter()
				.map(|Each| Each.Cells.len())
				.sum::<usize>();

	let Assignments_Count:usize = Matrix
		.Assignments
		.iter()
		.map(|Each| Each.Features.len() + Each.Capabilities.len())
		.sum();

	let Errors =
		Matrix.Findings.iter().filter(|Each| Each.Severity == "Error").count();

	let Warnings = Matrix
		.Findings
		.iter()
		.filter(|Each| Each.Severity == "Warning")
		.count();

	let Unclassified = Matrix
		.Omissions
		.iter()
		.filter(|Each| Each.Policy == Contract::Omission_Unclassified)
		.count();

	Matrix.Counts = CountsRow {
		Profiles:Matrix.Profiles.len(),

		Features:Matrix.Features.len(),

		Capabilities:Matrix.Capabilities.len(),

		Cells,

		Assignments:Assignments_Count,

		Available:Available_Assignments,

		Unavailable:Assignments_Count.saturating_sub(Available_Assignments),

		Default:Default_Assignments,

		OptIn:OptIn_Assignments,

		Omissions:Matrix.Omissions.len(),

		Unclassified,

		Regressions:Matrix.Regressions.len(),

		Errors,

		Warnings,
	};

	Matrix.Digest = Digest_Of(&Matrix)?;

	Ok(Matrix)
}

/// Classify an unavailable feature cell into an omission policy.
fn Omission_Policy(
	Registry:&Facts::Feature,

	Plan:Plan,

	Total:usize,

	Any_Reachable:bool,

	_Key:&str,
) -> (String, String) {

	if Total == 0 {
		return (
			Contract::Omission_NotApplicable.to_string(),

			String::from("no profiles in this plan/flavor"),
		);
	}

	let Policy = Registry.Policy.as_str();

	if Any_Reachable {
		return match Policy {
			// Explicit opt-in: opt-in features, build-only gates and the debug
			// DevLog gate are reachable but not selected by a generated
			// profile. They are accepted OptInRequired omissions.
			"OptIn" | "BuildOnly" | "DevLog" | "Reactor" => {
				(
					Contract::Omission_OptInRequired.to_string(),

					format!(
						"reachable opt-in; 0 of {Total} profiles in this plan/flavor select it"
					),
				)
			},

			"Default" | "Route" | "ReactorUmbrella" => {
				(
					Contract::Omission_DeclaredUnavailable.to_string(),

					format!(
						"policy {Policy} but reachable and selected by 0 of {Total} profiles in this plan/flavor"
					),
				)
			},

			_ => {
				(
					Contract::Omission_Unclassified.to_string(),

					format!("unknown feature policy `{Policy}`"),
				)
			},
		};
	}

	match Policy {
		// A route gate compiled under FeatureCore whose preset-derived branch
		// is inactive for this flavor: compiled but not applicable here.
		"Route" => {
			(
				Contract::Omission_NotApplicable.to_string(),

				String::from(
					"route gate compiled under FeatureCore; route branch inactive for this profile/flavor",
				),
			)
		},

		"Reactor" | "ReactorUmbrella" if Plan == Plan::Legacy => {
			(
				Contract::Omission_ReactorOnly.to_string(),

				String::from(
					"reactor slice compiled only under ReactorBackend / -reactor profiles",
				),
			)
		},

		"BuildOnly" if Plan == Plan::Legacy => {
			(
				Contract::Omission_ReactorOnly.to_string(),

				String::from(
					"build-only gate selected only by Reactor profiles",
				),
			)
		},

		"OptIn" | "BuildOnly" => {
			(
				Contract::Omission_NotApplicable.to_string(),

				String::from(
					"not available for any profile in this plan/flavor",
				),
			)
		},

		"Default" | "Reactor" | "ReactorUmbrella" | "DevLog" => {
			(
				Contract::Omission_NotApplicable.to_string(),

				String::from(
					"declared constraints exclude every profile in this plan/flavor",
				),
			)
		},

		_ => {
			(
				Contract::Omission_Unclassified.to_string(),

				format!("unknown feature policy `{Policy}`"),
			)
		},
	}
}

/// The Legacy/Reactor parity status of one feature/capability x flavor.
fn Parity_Of(
	Kind:&str,

	Key:&str,

	Flavor:Flavor,

	Legacy:&CellRow,

	Reactor:&CellRow,

	Policy:&str,
) -> ParityRow {

	let Legacy_Available = Is_Available(&Legacy.Availability);

	let Reactor_Available = Is_Available(&Reactor.Availability);

	let Status = match (Legacy_Available, Reactor_Available) {
		(true, true) => Contract::Parity_Both,

		(false, true) => {
			match Legacy.Policy.as_str() {
				Contract::Omission_ReactorOnly => Contract::Parity_ReactorOnly,

				Contract::Omission_OptInRequired => "LegacyOptIn",

				Contract::Omission_DeclaredUnavailable
				| Contract::Omission_Unclassified => Contract::Parity_LegacyDropped,

				_ => Contract::Parity_LegacyDropped,
			}
		},

		(true, false) => {
			match Reactor.Policy.as_str() {
				Contract::Omission_LegacyOnly => Contract::Parity_LegacyOnly,

				Contract::Omission_OptInRequired => "ReactorOptIn",

				Contract::Omission_DeclaredUnavailable
				| Contract::Omission_Unclassified => Contract::Parity_ReactorDropped,

				_ => Contract::Parity_ReactorDropped,
			}
		},

		(false, false) => {
			if Legacy.Policy == Contract::Omission_DeclaredUnavailable
				|| Reactor.Policy == Contract::Omission_DeclaredUnavailable
			{
				Contract::Parity_DeclaredUnavailable
			} else if Legacy.Policy == Contract::Omission_Unclassified
				|| Reactor.Policy == Contract::Omission_Unclassified
			{
				Contract::Parity_Unclassified
			} else if matches!(
				Legacy.Policy.as_str(),
				Contract::Omission_NotApplicable
					| Contract::Omission_ReactorOnly
			) && matches!(
				Reactor.Policy.as_str(),
				Contract::Omission_NotApplicable
					| Contract::Omission_LegacyOnly
			) {
				Contract::Parity_NotApplicable
			} else if Legacy.Policy == Contract::Omission_OptInRequired
				|| Reactor.Policy == Contract::Omission_OptInRequired
			{
				Contract::Parity_OptIn
			} else {
				Contract::Parity_Unclassified
			}
		},
	};

	ParityRow {
		Kind:Kind.to_string(),

		ID:Key.to_string(),

		Flavor,

		Legacy:Legacy.Availability.clone(),

		Reactor:Reactor.Availability.clone(),

		Status:Status.to_string(),

		Policy:Policy.to_string(),
	}
}
