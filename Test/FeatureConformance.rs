//! # LibraryMaintain::Test::FeatureConformance: the feature x strategy x flavor gate
//!
//! Repository-level regression tests for the generated conformance matrix:
//! 96 profiles (48 Legacy + 48 Reactor) across all eight flavors, every
//! FeatureCore feature and capability classified, every unavailable cell
//! carrying an accepted omission policy, Legacy/Reactor parity without drops,
//! the accepted behavior-loss baseline with zero regressions, zero error
//! findings and fresh canonical artifacts plus a verifiable certificate.
//!
//! Run with `cargo test -p Maintain --test FeatureConformance` (opt-in test
//! target; a normal build never compiles or runs it). The test never writes:
//! the baseline is accepted and artifacts are emitted only by the canonical
//! `Maintain FeatureConformance [--AcceptBaseline]` verb.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Hosted::Derivation::{Domain as _, Machine};
use LibraryMaintain::FeatureConformance::{
	Baseline,
	Contract,
	Derive::{Domain, Input},
	Model::{Flavor, Plan},
	Render,
};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn conformance_matrix_is_green_for_all_profiles_plans_and_flavors() {
	let Root = root();

	let Machine = Machine::New();

	let Outcome = Machine
		.Derive::<Domain>(&Input::New(&Root))
		.expect("feature conformance derive");

	let Matrix = &Outcome.Value;

	let Registry_Features = ::FeatureCore::Registry::Feature::Features::Fn().len();

	let Registry_Capabilities = ::FeatureCore::Registry::Capability::Capabilities::Fn().len();

	assert_eq!(Matrix.Schema, "land.feature-conformance-matrix/1");

	assert_eq!(Matrix.Domain, Contract::DomainID);

	assert_eq!(
		Matrix.Counts.Profiles,
		LibraryMaintain::Build::Resolution::Profile_Descriptor::All().len()
	);

	assert_eq!(Matrix.Counts.Features, Registry_Features);

	assert_eq!(Matrix.Counts.Capabilities, Registry_Capabilities);

	let Plan_Count = Plan::All().len();

	let Flavor_Count = Flavor::All().len();

	assert_eq!(
		Matrix.Counts.Cells,
		(Registry_Features + Registry_Capabilities) * Plan_Count * Flavor_Count
	);

	let Accepted_Baseline = Baseline::Read(&Root)
		.expect("typed feature conformance baseline")
		.expect("accepted feature conformance baseline");

	assert_eq!(Accepted_Baseline.Schema, "land.feature-conformance-baseline/1");

	assert_eq!(
		Accepted_Baseline.Cells.len(),
		Matrix.Counts.Cells,
		"the typed baseline covers every feature/capability x plan x flavor cell"
	);

	assert_eq!(
		Matrix.Counts.Assignments,
		Matrix.Counts.Profiles * (Registry_Features + Registry_Capabilities)
	);

	assert_eq!(
		Matrix.Counts.Unclassified, 0,
		"every omission must be classified"
	);

	assert_eq!(
		Matrix.Counts.Errors,
		0,
		"error findings: {:?}",
		Matrix.Errors()
	);

	assert!(
		Matrix.Ok(),
		"conformance invariants failed: {:?}",
		Matrix.Invariants.iter().filter(|Each| !Each.Ok).collect::<Vec<_>>()
	);

	for Plan in Plan::All() {
		for Flavor in Flavor::All() {
			assert!(
				Matrix
					.Profiles
					.iter()
					.filter(|Each| Each.Plan == Plan && Each.Flavor == Flavor)
					.count()
					> 0,
				"no profiles for {} / {}",
				Plan.Label(),
				Flavor.Label()
			);
		}
	}

	// Every unavailable cell has an accepted omission policy; available cells
	// have none.
	for Row in &Matrix.Features {
		for Cell in &Row.Cells {
			let Omission = Matrix.Omissions.iter().find(|Each| {
				Each.Kind == "Feature"
					&& Each.ID == Row.Key
					&& Each.Plan == Cell.Plan
					&& Each.Flavor == Cell.Flavor
			});

			match Cell.Available {
				0 => {
					let Omission = Omission.unwrap_or_else(|| {
						panic!(
							"unavailable feature `{}` {} / {} has no omission policy",
							Row.Key,
							Cell.Plan.Label(),
							Cell.Flavor.Label()
						)
					});

					assert!(
						Contract::Accepted_Omissions
							.contains(&Omission.Policy.as_str()),
						"feature `{}` {} / {} omission policy `{}` is not accepted",
						Row.Key,
						Cell.Plan.Label(),
						Cell.Flavor.Label(),
						Omission.Policy
					);
				},

				_ => {
					assert!(
						Omission.is_none(),
						"available feature `{}` {} / {} carries an omission row",
						Row.Key,
						Cell.Plan.Label(),
						Cell.Flavor.Label()
					)
				},
			}
		}
	}

	for Row in &Matrix.Capabilities {
		for Cell in &Row.Cells {
			assert_eq!(
				Cell.Available,
				Cell.Profiles,
				"capability `{}` {} / {} is not configured in every profile",
				Row.Key,
				Cell.Plan.Label(),
				Cell.Flavor.Label()
			);
		}
	}

	// No parity drop: a feature/capability available in one plan is either
	// available in the other plan or explicitly opt-in/strategy-only there.
	for Row in &Matrix.Parity {
		assert!(
			!matches!(
				Row.Status.as_str(),
				Contract::Parity_ReactorDropped
					| Contract::Parity_LegacyDropped
					| Contract::Parity_DeclaredUnavailable
					| Contract::Parity_Unclassified
			),
			"{} `{}` {} parity is {} (Legacy={}, Reactor={})",
			Row.Kind,
			Row.ID,
			Row.Flavor.Label(),
			Row.Status,
			Row.Legacy,
			Row.Reactor
		);
	}

	// No behavior-loss regression against the accepted baseline.
	assert!(
		Matrix
			.Regressions
			.iter()
			.all(|Each| Each.Status == Contract::Regression_StrategyChanged),
		"behavior-loss regressions: {:?}",
		Matrix
			.Regressions
			.iter()
			.filter(|Each| Each.Status != Contract::Regression_StrategyChanged)
			.collect::<Vec<_>>()
	);

	// Generated artifacts are fresh and the certificate verifies.
	let Checked =
		Machine.Check::<Domain>(&Input::New(&Root)).expect("check artifacts");

	let Stale: Vec<String> = Checked
		.iter()
		.filter(|Each| Each.Changed)
		.map(|Each| Each.Path.display().to_string())
		.collect();

	assert!(
		Stale.is_empty(),
		"stale or missing conformance artifacts (run `Maintain FeatureConformance`): {Stale:?}"
	);

	let Certificate =
		Hosted::Certificate::Read(&Root, Contract::CertificatePath)
			.expect("committed conformance certificate");

	assert_eq!(
		Certificate, Outcome.Certificate,
		"committed certificate equals the engine certificate"
	);

	assert!(
		Hosted::Certificate::Verify(&Certificate).is_empty(),
		"certificate verify problems: {:?}",
		Hosted::Certificate::Verify(&Certificate)
	);

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Certificate, &Root)
			.is_empty(),
		"certificate freshness problems: {:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Certificate, &Root)
	);

	// The report renders deterministically from the same typed view.
	assert!(Render::Report(Matrix).contains("# Feature conformance matrix"));
}

#[test]
fn conformance_gate_passes_on_the_repository() {
	LibraryMaintain::FeatureConformance::Gate::Check(&root())
		.expect("feature conformance gate");
}
