//! # FeatureConformance::Validate: structural invariants of the conformance matrix
//!
//! ## Contract
//!
//! - `Invariants(&Matrix, Baseline_Present) -> Vec<InvariantRow>`: evaluate
//!   every structural invariant over the assembled matrix: schema, digest,
//!   profiles (96 = 48 Legacy + 48 Reactor, every base in both plans, every
//!   flavor in both plans), registry uniqueness, complete classification,
//!   16-cell coverage, accepted omission policies, Legacy/Reactor parity,
//!   selection policy, requirement closure, conformance hooks, canonical
//!   registry/fork findings, strategy completeness, capability validity, the
//!   behavior-loss baseline and zero error findings.
//! - `MUST` collect every problem before returning; nothing is short-circuited.
//!
//! ## Limits
//!
//! - Pure over the matrix rows; no file reads and no writes.
//! - `Baseline_Present` is passed by `Compute` because a missing baseline is a
//!   gate failure but still allows the bootstrap matrix to be emitted.

use std::collections::{BTreeMap, BTreeSet};

use super::{
	Compute,
	Contract,
	Model::{Flavor, InvariantRow, Matrix, Plan, Schema},
};

/// Expected number of generated profiles (48 base x 2 strategy variations).
pub const Expected_Profiles:usize = 96;

fn Bounded(Problems:&[String]) -> String {

	let Total = Problems.len();

	let Shown:Vec<String> = Problems
		.iter()
		.take(8)
		.map(|Each| {
			let Clean = Each.replace(['\r', '\n'], " ");

			match Clean.char_indices().nth(240) {
				Some((Index, _)) => format!("{}…", &Clean[..Index]),

				None => Clean,
			}
		})
		.collect();

	if Total > 8 {
		format!("{}; …(+{} more)", Shown.join("; "), Total - 8)
	} else {
		Shown.join("; ")
	}
}

fn Check(ID:&str, Problems:&[String], Ok_Detail:String) -> InvariantRow {

	InvariantRow {
		ID:ID.to_string(),

		Ok:Problems.is_empty(),

		Detail:match Problems.is_empty() {
			true => Ok_Detail,

			false => Bounded(Problems),
		},
	}
}

fn Has_Finding(Matrix:&Matrix, Codes:&[&str]) -> Vec<String> {

	Matrix
		.Findings
		.iter()
		.filter(|Each| {
			Each.Severity == "Error" && Codes.contains(&Each.Code.as_str())
		})
		.map(|Each| format!("{}: {}", Each.Code, Each.Subject))
		.collect()
}

/// Evaluate every structural invariant of one assembled matrix.
pub fn Invariants(Matrix:&Matrix, Baseline_Present:bool) -> Vec<InvariantRow> {

	let mut Out:Vec<InvariantRow> = Vec::new();

	// 1. Schema.
	Out.push(Check(
		"Schema",

		&match Matrix.Schema == Schema {
			true => Vec::new(),

			false => {
				vec![format!("schema `{}` is not `{Schema}`", Matrix.Schema)]
			},
		},

		Matrix.Schema.clone(),
	));

	// 2. Digest (checked when a digest has been stamped).
	let Digest_Problems = if Matrix.Digest.is_empty() {
		Vec::new()
	} else {
		match Compute::Digest_Of(Matrix) {
			Ok(Expected) if Expected == Matrix.Digest => Vec::new(),

			Ok(Expected) => {
				vec![format!(
					"digest `{}` does not match recomputed `{Expected}`",

					Matrix.Digest
				)]
			},

			Err(Why) => vec![Why],
		}
	};

	Out.push(Check(
		"Digest",

		&Digest_Problems,

		if Matrix.Digest.is_empty() {
			String::from("unstamped")
		} else {
			Matrix.Digest.clone()
		},
	));

	// 3. Profiles: 96 = 48 Legacy + 48 Reactor, every base in both plans, every
	//    flavor in both plans, unique names.
	let mut Problems:Vec<String> = Vec::new();

	if Matrix.Profiles.len() != Expected_Profiles {
		Problems.push(format!(
			"{} profiles resolved, expected {Expected_Profiles}",

			Matrix.Profiles.len()
		));
	}

	let Legacy =
		Matrix.Profiles.iter().filter(|Each| Each.Plan == Plan::Legacy).count();

	let Reactor = Matrix
		.Profiles
		.iter()
		.filter(|Each| Each.Plan == Plan::Reactor)
		.count();

	if Legacy != Expected_Profiles / 2 || Reactor != Expected_Profiles / 2 {
		Problems.push(format!(
			"plan split is Legacy={Legacy} Reactor={Reactor}, expected {}/{}",

			Expected_Profiles / 2,

			Expected_Profiles / 2
		));
	}

	let mut Bases:BTreeMap<&str, BTreeSet<Plan>> = BTreeMap::new();

	let mut Names:BTreeSet<&str> = BTreeSet::new();

	for Profile in &Matrix.Profiles {
		if !Names.insert(Profile.Name.as_str()) {
			Problems.push(format!("duplicate profile `{}`", Profile.Name));
		}

		Bases.entry(Profile.Base.as_str()).or_default().insert(Profile.Plan);
	}

	for (Base, Plans) in &Bases {
		if Plans.len() != 2 {
			Problems.push(format!(
				"base profile `{Base}` does not have both Legacy and Reactor variations"
			));
		}
	}

	for Plan in Plan::All() {
		for Flavor in Flavor::All() {
			let Count = Matrix
				.Profiles
				.iter()
				.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
				.count();

			if Count == 0 {
				Problems.push(format!(
					"no profiles for {} / {}",

					Plan.Label(),

					Flavor.Label()
				));
			}
		}
	}

	Out.push(Check(
		"Profiles",

		&Problems,

		format!(
			"{} profiles: Legacy={Legacy} Reactor={Reactor}, all 8 flavors in both plans",

			Matrix.Profiles.len()
		),
	));

	// 4. Registry: non-empty, unique keys.
	let mut Problems:Vec<String> = Vec::new();

	if Matrix.Features.is_empty() {
		Problems.push(String::from("registry declares no features"));
	}

	if Matrix.Capabilities.is_empty() {
		Problems.push(String::from("registry declares no capabilities"));
	}

	let mut Feature_Keys:BTreeSet<&str> = BTreeSet::new();

	for Row in &Matrix.Features {
		if !Feature_Keys.insert(Row.Key.as_str()) {
			Problems.push(format!("duplicate feature key `{}`", Row.Key));
		}
	}

	let mut Capability_Keys:BTreeSet<&str> = BTreeSet::new();

	for Row in &Matrix.Capabilities {
		if !Capability_Keys.insert(Row.Key.as_str()) {
			Problems.push(format!("duplicate capability key `{}`", Row.Key));
		}
	}

	Out.push(Check(
		"Registry",

		&Problems,

		format!(
			"{} features and {} capabilities, unique keys",

			Matrix.Features.len(),

			Matrix.Capabilities.len()
		),
	));

	// 5. Classification: every profile classifies every feature and capability.
	let mut Problems:Vec<String> = Vec::new();

	let Expected_Assignments = Matrix.Profiles.len()

		* (Matrix.Features.len() + Matrix.Capabilities.len());

	let Actual_Assignments:usize = Matrix
		.Assignments
		.iter()
		.map(|Each| Each.Features.len() + Each.Capabilities.len())
		.sum();

	if Actual_Assignments != Expected_Assignments {
		Problems.push(format!(
			"{Actual_Assignments} assignments, expected {Expected_Assignments}"
		));
	}

	for Assignment in &Matrix.Assignments {
		for Key in Feature_Keys.iter().chain(Capability_Keys.iter()) {
			let Row = Assignment
				.Features
				.get(*Key)
				.or_else(|| Assignment.Capabilities.get(*Key));

			match Row {
				None => {
					Problems.push(format!(
						"profile `{}` has no classification for `{Key}`",

						Assignment.Profile
					))
				},

				Some(Row) => {
					if Row.Availability.is_empty()

						|| Row.Availability
							== Contract::Availability_Unclassified
					{
						Problems.push(format!(
							"profile `{}` `{Key}` has unclassified availability",

							Assignment.Profile
						));
					}

					if Row.Selection.is_empty()

						|| Row.Selection == Contract::Selection_Unclassified
					{
						Problems.push(format!(
							"profile `{}` `{Key}` has unclassified selection",

							Assignment.Profile
						));
					}

					if Row.Strategy.is_empty() {
						Problems.push(format!(
							"profile `{}` `{Key}` has no strategy",

							Assignment.Profile
						));
					}
				},
			}
		}
	}

	Out.push(Check(
		"Classification",

		&Problems,

		format!(
			"{Actual_Assignments} explicit profile assignments across {} profiles",

			Matrix.Profiles.len()
		),
	));

	// 6. Coverage: 16 cells per row, counts consistent with the profiles.
	let mut Problems:Vec<String> = Vec::new();

	let Profiles_By_Cell:BTreeMap<(Plan, Flavor), usize> = {
		let mut Map:BTreeMap<(Plan, Flavor), usize> = BTreeMap::new();

		for Profile in &Matrix.Profiles {
			*Map.entry((Profile.Plan, Profile.Flavor)).or_insert(0) += 1;
		}

		Map
	};

	let mut Cells_Count = 0usize;

	let Rows:Vec<(&str, &str, &[super::Model::CellRow])> = Matrix
		.Features
		.iter()
		.map(|Each| ("Feature", Each.Key.as_str(), Each.Cells.as_slice()))
		.chain(Matrix.Capabilities.iter().map(|Each| {
			("Capability", Each.Key.as_str(), Each.Cells.as_slice())
		}))
		.collect();

	for (Kind, Key, Cells) in &Rows {
		Cells_Count += Cells.len();

		if Cells.len() != 16 {
			Problems.push(format!(
				"{Kind} `{Key}` has {} cells, expected 16",

				Cells.len()
			));
		}

		let mut Seen:BTreeSet<(Plan, Flavor)> = BTreeSet::new();

		for Cell in *Cells {
			if !Seen.insert((Cell.Plan, Cell.Flavor)) {
				Problems.push(format!(
					"{Kind} `{Key}` has a duplicate {} / {} cell",

					Cell.Plan.Label(),

					Cell.Flavor.Label()
				));
			}

			let Expected = Profiles_By_Cell
				.get(&(Cell.Plan, Cell.Flavor))
				.copied()
				.unwrap_or(0);

			if Cell.Profiles != Expected {
				Problems.push(format!(
					"{Kind} `{Key}` {} / {} counts {} profiles, resolved {Expected}",

					Cell.Plan.Label(),

					Cell.Flavor.Label(),

					Cell.Profiles
				));
			}

			if Cell.Available > Cell.Profiles {
				Problems.push(format!(
					"{Kind} `{Key}` {} / {} has {} available of {} profiles",

					Cell.Plan.Label(),

					Cell.Flavor.Label(),

					Cell.Available,

					Cell.Profiles
				));
			}

			if Cell.MissingProfiles.len() + Cell.Available != Cell.Profiles
				&& Cell.Available > 0
			{
				Problems.push(format!(
					"{Kind} `{Key}` {} / {} missing-profile list does not close the count",

					Cell.Plan.Label(),

					Cell.Flavor.Label()
				));
			}
		}
	}

	Out.push(Check(
		"Coverage",

		&Problems,

		format!("{Cells_Count} cells = {} rows x 16 plan x flavor", Rows.len()),
	));

	// 7. Omissions: every unavailable cell has an accepted policy; no
	//    unclassified or declared-unavailable omission survives.
	let mut Problems:Vec<String> = Vec::new();

	let Unavailable_Cells:Vec<(&str, &str, Plan, Flavor)> = Rows
		.iter()
		.flat_map(|(Kind, Key, Cells)| {
			Cells
				.iter()
				.filter(|Cell| Cell.Available == 0)
				.map(move |Cell| (*Kind, *Key, Cell.Plan, Cell.Flavor))
		})
		.collect();

	let Omission_Keys:BTreeSet<(&str, &str, Plan, Flavor)> = Matrix
		.Omissions
		.iter()
		.map(|Each| {
			(Each.Kind.as_str(), Each.ID.as_str(), Each.Plan, Each.Flavor)
		})
		.collect();

	for (Kind, Key, Plan, Flavor) in &Unavailable_Cells {
		if !Omission_Keys.contains(&(*Kind, *Key, *Plan, *Flavor)) {
			Problems.push(format!(
				"unavailable {Kind} `{Key}` {}/{} has no omission policy",

				Plan.Label(),

				Flavor.Label()
			));
		}
	}

	if Omission_Keys.len() != Matrix.Omissions.len() {
		Problems.push(format!(
			"{} omission rows are duplicated",

			Matrix.Omissions.len() - Omission_Keys.len()
		));
	}

	if Matrix.Omissions.len() != Unavailable_Cells.len() {
		Problems.push(format!(
			"{} omission rows for {} unavailable cells",

			Matrix.Omissions.len(),

			Unavailable_Cells.len()
		));
	}

	for Omission in &Matrix.Omissions {
		if !Contract::Accepted_Omissions.contains(&Omission.Policy.as_str()) {
			Problems.push(format!(
				"{} `{}` {}/{} omission policy `{}` is not accepted: {}",

				Kind_Of(Omission),

				Omission.ID,

				Omission.Plan.Label(),

				Omission.Flavor.Label(),

				Omission.Policy,

				Omission.Reason
			));
		}
	}

	Out.push(Check(
		"Omissions",

		&Problems,

		format!(
			"{} unavailable cells all carry an accepted omission policy ({} unclassified)",

			Matrix.Omissions.len(),

			Matrix
				.Omissions
				.iter()
				.filter(|Each| Each.Policy == Contract::Omission_Unclassified)
				.count()
		),
	));

	// 8. Parity: no
	//    ReactorDropped/LegacyDropped/DeclaredUnavailable/Unclassified.
	let mut Problems:Vec<String> = Vec::new();

	let Parity_Errors = [
		Contract::Parity_ReactorDropped,

		Contract::Parity_LegacyDropped,

		Contract::Parity_DeclaredUnavailable,

		Contract::Parity_Unclassified,
	];

	for Row in &Matrix.Parity {
		if Parity_Errors.contains(&Row.Status.as_str()) {
			Problems.push(format!(
				"{} `{}` {} is {} (Legacy={}, Reactor={})",

				Row.Kind,

				Row.ID,

				Row.Flavor.Label(),

				Row.Status,

				Row.Legacy,

				Row.Reactor
			));
		}
	}

	Out.push(Check(
		"Parity",

		&Problems,

		format!(
			"{} parity rows, no plan dropped a feature or capability the other plan exposes",

			Matrix.Parity.len()
		),
	));

	// 9. Selection: default-policy features are on by default where available;
	//    opt-in features stay opt-in; unavailable cells are Unavailable.
	let mut Problems:Vec<String> = Vec::new();

	for Row in &Matrix.Features {
		for Cell in &Row.Cells {
			if Cell.Available == 0 {
				if Cell.Selection != Contract::Selection_Unavailable {
					Problems.push(format!(
						"feature `{}` {} / {} is unavailable but selection is `{}`",

						Row.Key,

						Cell.Plan.Label(),

						Cell.Flavor.Label(),

						Cell.Selection
					));
				}

				continue;
			}

			let Expected = match Row.Policy.as_str() {
				"Default" | "Route" | "Reactor" | "ReactorUmbrella"
				| "DevLog" => Contract::Selection_Default,

				"OptIn" | "BuildOnly" => Contract::Selection_OptIn,

				_ => {
					Problems.push(format!(
						"feature `{}` has unknown policy `{}`",

						Row.Key, Row.Policy
					));

					continue;
				},
			};

			if Cell.Selection != Expected {
				Problems.push(format!(
					"feature `{}` policy {} is {} in {} / {} but selection is `{}`",

					Row.Key,

					Row.Policy,

					Expected,

					Cell.Plan.Label(),

					Cell.Flavor.Label(),

					Cell.Selection
				));
			}

			if Row.Policy == "Reactor" && Cell.Plan == Plan::Legacy {
				Problems.push(format!(
					"reactor-only feature `{}` is available in the Legacy plan for {}",

					Row.Key,

					Cell.Flavor.Label()
				));
			}
		}
	}

	for Row in &Matrix.Capabilities {
		for Cell in &Row.Cells {
			if Cell.Available == 0 {
				if Cell.Selection != Contract::Selection_Unavailable {
					Problems.push(format!(
						"capability `{}` {} / {} is unavailable but selection is `{}`",

						Row.Key,

						Cell.Plan.Label(),

						Cell.Flavor.Label(),

						Cell.Selection
					));
				}
			} else if Cell.Selection != Contract::Selection_Default {
				Problems.push(format!(
					"capability `{}` {} / {} is available but selection is `{}`",

					Row.Key,

					Cell.Plan.Label(),

					Cell.Flavor.Label(),

					Cell.Selection
				));
			}
		}
	}

	Out.push(Check(
		"Selection",

		&Problems,

		String::from(
			"default-policy features and capabilities are on by default where available; opt-in features stay opt-in",
		),
	));

	// 10. Requirements closure.
	let Problems = Has_Finding(
		Matrix,

		&["unknown-requirement", "requirement-unavailable"],
	);

	Out.push(Check(
		"Requirements",

		&Problems,

		String::from("every Requires edge resolves and is available wherever its feature is enabled"),
	));

	// 11. Conformance hooks.
	let Problems = Has_Finding(
		Matrix,

		&[
			"test-hook-missing",

			"conformance-hook-missing",

			"conformance-hook-empty",

			"hook-availability-drift",
		],
	);

	Out.push(Check(
		"Hooks",

		&Problems,

		String::from("every feature and capability names a test hook; every enabled feature carries a matching snapshot hook"),
	));

	// 12. Canonical registry / fork drift.
	let Problems = Has_Finding(
		Matrix,

		&[
			"fork-owner-drift",

			"fork-feature-registry",

			"unclassified-cargo-feature",

			"registry-feature-not-declared",

			"duplicate-feature-row",

			"orphan-cargo-feature",
		],
	);

	Out.push(Check(
		"Fork",

		&Problems,

		String::from("FeatureCore is the single registry; owning manifests and profile feature lists agree with it"),
	));

	// 13. Strategy completeness.
	let mut Problems:Vec<String> = Vec::new();

	for Row in &Matrix.Features {
		if Row.Strategy.is_empty() {
			Problems.push(format!("feature `{}` has no strategy", Row.Key));
		}

		for Cell in &Row.Cells {
			if Cell.Available > 0
				&& (Cell.Strategy.is_empty()
					|| Cell
						.Strategy
						.contains(Contract::Availability_Unclassified))

			{
				Problems.push(format!(
					"feature `{}` {} / {} has no classified strategy",

					Row.Key,

					Cell.Plan.Label(),

					Cell.Flavor.Label()
				));
			}
		}
	}

	for Row in &Matrix.Capabilities {
		if Row.Strategy.is_empty() {
			Problems.push(format!("capability `{}` has no strategy", Row.Key));
		}

		for Cell in &Row.Cells {
			if Cell.Available > 0
				&& (Cell.Strategy.is_empty()
					|| Cell
						.Availability
						.contains(Contract::Availability_Unclassified))

			{
				Problems.push(format!(
					"capability `{}` {} / {} has no classified strategy/availability",

					Row.Key,

					Cell.Plan.Label(),

					Cell.Flavor.Label()
				));
			}
		}
	}

	Out.push(Check(
		"Strategy",

		&Problems,

		String::from("every feature, capability and available cell carries a non-empty strategy and availability"),
	));

	// 14. Capability validity.
	let mut Problems = Has_Finding(
		Matrix,

		&[
			"invalid-capability-value",

			"capability-default-invalid",

			"capability-id-mismatch",

			"duplicate-capability",
		],
	);

	for Row in &Matrix.Capabilities {
		if Row.Values.is_empty()

			|| !Row.Values.iter().any(|Each| Each == &Row.Default)

		{
			Problems.push(format!(
				"capability `{}` has no valid default in its allowed values",

				Row.Key
			));
		}

		for Cell in &Row.Cells {
			if Cell.Available > 0
				&& Cell
					.Availability
					.contains(Contract::Availability_Unclassified)

			{
				Problems.push(format!(
					"capability `{}` {} / {} availability is unclassified",

					Row.Key,

					Cell.Plan.Label(),

					Cell.Flavor.Label()
				));
			}
		}
	}

	Out.push(Check(
		"Capabilities",

		&Problems,

		format!(
			"{} capabilities resolve to an allowed value in every profile",

			Matrix.Capabilities.len()
		),
	));

	// 15. Baseline: accepted, digest-valid and no behavior-loss regression.
	let mut Problems:Vec<String> = Vec::new();

	if !Baseline_Present {
		Problems.push(format!(
			"behavior-loss baseline is missing at {}; accept it explicitly with `{}`",

			Contract::BaselinePath,

			Contract::Accept_Baseline_Regen
		));
	}

	for Regression in &Matrix.Regressions {
		if Regression.Status != Contract::Regression_StrategyChanged {
			Problems.push(format!(
				"{} `{}` {} / {}: {} ({})",

				Regression.Kind,

				Regression.ID,

				Regression.Plan.Label(),

				Regression.Flavor.Label(),

				Regression.Status,

				Regression.Reason
			));
		}
	}

	Out.push(Check(
		"Baseline",

		&Problems,

		format!(
			"no behavior-loss regression against the accepted baseline ({} strategy-change warning(s))",

			Matrix
				.Regressions
				.iter()
				.filter(|Each| Each.Status == Contract::Regression_StrategyChanged)
				.count()
		),
	));

	// 16. Zero error findings.
	let Errors:Vec<String> = Matrix
		.Findings
		.iter()
		.filter(|Each| Each.Severity == "Error")
		.map(|Each| {
			format!("{} [{}] {}", Each.Code, Each.Subject, Each.Message)
		})
		.collect();

	Out.push(Check(
		"Findings",

		&Errors,

		format!(
			"0 error findings ({} warning(s), {} note(s))",

			Matrix
				.Findings
				.iter()
				.filter(|Each| Each.Severity == "Warning")
				.count(),

			Matrix
				.Findings
				.iter()
				.filter(|Each| Each.Severity == "Note")
				.count()
		),
	));

	Out
}

fn Kind_Of(Omission:&super::Model::OmissionRow) -> &'static str {

	if Omission.Kind == "Feature" { "feature" } else { "capability" }
}
