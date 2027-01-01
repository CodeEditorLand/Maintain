//! # FeatureConformance::Facts: project the canonical FeatureCore facts
//!
//! ## Contract
//!
//! - `FeatureConformanceFactsRow`: the normalized, owned conformance facts: the
//!   FeatureCore derived features and capabilities, the resolved profile
//!   snapshots, the committed typed behavior-loss baseline projection (when
//!   present) and the findings projected from the canonical core (its failed
//!   invariants and non-fatal gaps) plus the parallel-registry fork scan.
//! - `From_Core(&Core, Root)`: projects the already-derived canonical
//!   `FeatureCore::Model::Core` output (the `Domain::Derive` adapter obtains it
//!   through `Context::Derive::<FeatureCore::Derive::Domain>`, so the
//!   dependency is folded into the conformance key); the conformance layer
//!   never re-resolves profiles, re-reads Cargo manifests or keeps its own
//!   registry. `Fn(Root)` is the standalone convenience wrapper that derives
//!   the core first. Registry/manifest parity, unique IDs, requirement closure,
//!   umbrella membership and profile coverage are owned by
//!   `FeatureCore::Validate`; their failures arrive here as `FeatureCore`
//!   findings instead of being re-implemented.
//! - `MUST NOT` declare a second feature table, a second profile table or a
//!   second availability rule: every row is projected from the `Core` output,
//!   and the only local decision is the canonical conformance key (`ID` when
//!   globally unique, `Owner::ID` for duplicate Cargo feature names across
//!   owners).
//!
//! ## Limits
//!
//! - Snapshots are aligned with the feature rows positionally because
//!   `FeatureSnapshot.Features` is ordered by the registry; `Core` carries the
//!   same order. A length, ID or Owner mismatch is reported as a fact problem,
//!   never silently paired.
//! - Reads only; no writes and no environment mutation.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::{Contract, Fork, Model::Baseline as BaselineModel};

/// One FeatureCore feature row projected into conformance facts.
#[derive(Clone, Debug)]
pub struct Feature {
	pub ID: String,

	pub Owner: String,

	pub Domain: String,

	pub Strategy: String,

	pub Requires: Vec<String>,

	pub Policy: String,

	pub TestHooks: Vec<String>,
}

/// One FeatureCore capability row projected into conformance facts.
#[derive(Clone, Debug)]
pub struct Capability {
	pub ID: String,

	pub Name: String,

	pub Default: String,

	pub Values: Vec<String>,

	pub Strategy: String,

	pub TestHooks: Vec<String>,
}

/// One feature's resolved state in one profile snapshot.
#[derive(Clone, Debug)]
pub struct SnapshotFeature {
	pub ID: String,

	pub Owner: String,

	pub Enabled: bool,

	pub Reachable: bool,

	pub Strategy: String,

	pub Availability: String,

	pub Reason: String,
}

/// One conformance hook recorded for an enabled feature in a snapshot.
#[derive(Clone, Debug)]
pub struct Hook {
	pub Feature: String,

	pub Family: String,

	pub Availability: String,
}

/// One resolved profile snapshot projected into conformance facts.
#[derive(Clone, Debug)]
pub struct Snapshot {
	pub Profile: String,

	pub Base: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Reactor: bool,

	pub CargoProfile: String,

	pub CargoFeatures: Vec<String>,

	pub Capabilities: BBTreeMap<String, String>,

	pub Features: Vec<SnapshotFeature>,

	pub Hooks: Vec<Hook>,
}

/// The normalized conformance facts.
#[derive(Clone, Debug)]
pub struct FeatureConformanceFactsRow {
	pub Features: Vec<Feature>,

	pub Capabilities: Vec<Capability>,

	pub Snapshots: Vec<Snapshot>,

	pub Baseline: Option<BaselineModel>,

	pub ForkFindings: Vec<Fork::Finding>,
}

/// The canonical conformance key for one feature: `ID` when globally unique,
/// `Owner::ID` when two owners declare the same Cargo feature name.
pub fn Feature_Key(Owner: &str, ID: &str, Duplicated: bool) -> String {
	if Duplicated { format!("{Owner}::{ID}") } else { ID.to_string() }
}

fn Strings(Values: &[String]) -> Vec<String> { Values.to_vec() }

/// Read every canonical fact the conformance derivation needs from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when the canonical FeatureCore
/// derivation or the baseline cannot be read.
pub fn Fn(Root: &Path) -> Result<FeatureConformanceFactsRow, String> {
	let Core = crate::FeatureCore::Derive::Fn(Root)
		.map_err(|Cause| format!("FeatureCore derive: {Cause}"))?;

	From_Core(&Core, Root)
}

/// Project the canonical core (already derived by the caller) into the
/// normalized conformance facts plus the baseline and fork scan.
///
/// # Errors
///
/// Returns a message naming the source when the baseline cannot be read, a
/// snapshot row disagrees with the registry or the fork scan fails.
pub fn From_Core(
	Core: &::FeatureCore::Model::Core,

	Root: &Path,
) -> Result<FeatureConformanceFactsRow, String> {
	let Features: Vec<Feature> = Core
		.Features
		.iter()
		.map(|Owned| {
			Feature {
				ID: Owned.ID.clone(),
				Owner: Owned.Owner.clone(),
				Domain: Owned.Domain.clone(),
				Strategy: Owned.Strategy.Key().to_string(),
				Requires: Owned.Requires.clone(),
				Policy: Owned.Policy.Key().to_string(),
				TestHooks: Owned.TestHooks.clone(),
			}
		})
		.collect();

	let Capabilities: Vec<Capability> = Core
		.Capabilities
		.iter()
		.map(|Owned| {
			Capability {
				ID: Owned.ID.clone(),
				Name: Owned.Name.clone(),
				Default: Owned.Default.clone(),
				Values: Owned.Values.clone(),
				Strategy: Owned.Strategy.Key().to_string(),
				TestHooks: Owned.TestHooks.clone(),
			}
		})
		.collect();

	let mut ForkFindings: Vec<Fork::Finding> = Vec::new();

	// Canonical core invariants: `FeatureCoreCheck` is the one registry gate.
	// A failed core invariant is projected here as context (a Note), never
	// duplicated as a conformance error; conformance findings stay the ones
	// only this layer owns (omission policy, parity drops, behavior loss,
	// hooks, parallel registries).
	for Each in &Core.Invariants {
		if !Each.Ok {
			ForkFindings.push(Fork::Finding {
				Severity: String::from("Note"),
				Code: String::from("feature-core-context"),
				Message: format!(
					"FeatureCore invariant `{}` fails (owned by FeatureCoreCheck): {}",
					Each.ID, Each.Detail
				),
				Subject: format!("FeatureCore:{}", Each.ID),
			});
		}
	}

	for Each in &Core.Gaps {
		ForkFindings.push(Fork::Finding {
			Severity: String::from("Note"),
			Code: String::from("feature-core-gap"),
			Message: Each.Detail.clone(),
			Subject: format!("FeatureCore:{}", Each.ID),
		});
	}

	// Parallel-registry scan: the one check FeatureCore does not own.
	ForkFindings.extend(Fork::Registry_Forks(Root)?);

	let mut Snapshots: Vec<Snapshot> = Vec::new();

	for Snapshot in &Core.Profiles {
		if Snapshot.Features.len() != Features.len() {
			return Err(format!(
				"FeatureCore snapshot `{}`: {} feature rows for {} registry rows",
				Snapshot.Profile,
				Snapshot.Features.len(),
				Features.len()
			));
		}

		let mut SnapshotRows: Vec<SnapshotFeature> =
			Vec::with_capacity(Snapshot.Features.len());

		for (Index, Row) in Snapshot.Features.iter().enumerate() {
			let Expected = &Features[Index];

			if Row.ID != Expected.ID || Row.Owner != Expected.Owner {
				return Err(format!(
					"FeatureCore snapshot `{}`: row {Index} is `{}::{}` but registry row is `{}::{}`; snapshots must stay aligned with the core feature rows",
					Snapshot.Profile,
					Row.Owner,
					Row.ID,
					Expected.Owner,
					Expected.ID
				));
			}

			SnapshotRows.push(SnapshotFeature {
				ID: Row.ID.clone(),
				Owner: Row.Owner.clone(),
				Enabled: Row.Enabled,
				Reachable: Row.Reachable,
				Strategy: Row.Strategy.Key().to_string(),
				Availability: Row.Availability.Key().to_string(),
				Reason: Row.Reason.clone(),
			});
		}

		let Hooks: Vec<Hook> = Snapshot
			.Conformance
			.iter()
			.map(|Each| {
				Hook {
					Feature: Each.Feature.clone(),
					Family: Each.Family.clone(),
					Availability: Each.Availability.Key().to_string(),
				}
			})
			.collect();

		Snapshots.push(Snapshot {
			Profile: Snapshot.Profile.clone(),
			Base: Snapshot.Base.clone(),
			Shell: Snapshot.Shell.clone(),
			Workbench: Snapshot.Workbench.clone(),
			ExtensionHost: Snapshot.ExtensionHost.clone(),
			Transport: Snapshot.Transport.clone(),
			Reactor: Snapshot.Reactor,
			CargoProfile: Snapshot.CargoProfile.clone(),
			CargoFeatures: Snapshot.CargoFeatures.clone(),
			Capabilities: Snapshot.Capabilities.clone(),
			Features: SnapshotRows,
			Hooks,
		});
	}

	Ok(FeatureConformanceFactsRow {
		Features,
		Capabilities,
		Snapshots,
		Baseline: super::Baseline::Read(Root)?,
		ForkFindings,
	})
}

/// Read the behavior-loss baseline from `Root`: `Ok(None)` when the ratchet
/// has not been accepted yet, an error when it exists but is malformed.
///
/// # Errors
///
/// Returns a message naming the baseline path when it cannot be parsed.
pub fn Read_Baseline(Root: &Path) -> Result<Option<BaselineModel>, String> {
	super::Baseline::Read(Root)
}

/// The repository-relative baseline path.
pub fn Baseline_Path() -> &'static str { Contract::BaselinePath }
