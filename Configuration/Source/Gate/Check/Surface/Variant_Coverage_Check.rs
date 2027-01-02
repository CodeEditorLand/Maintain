//! # Gate::Check::Surface::Internal::Variant_Coverage_Check: every build variant/profile keeps full Surface coverage
//!
//! ## Contract
//!
//! - `Fn`: derives the profile-parameterized surface matrix through
//!   `FeatureCore::ProfileSurfaces::Matrix` (which resolves every generated
//!   profile from `FeatureCore::Resolve::All` +
//!   `Build::Resolution::Profile_Descriptor::All` and projects the canonical
//!   `SurfaceDescriptor` rows through the shared
//!   `Common::Surface::Validate::Conform` helpers) and validates it through
//!   `FeatureCore::ProfileSurfaces::Validate`.
//! - Every generated profile (all 96: base and `-reactor`; Tauri/Electron/
//!   Browser/Node shells; Mountain Full/RustOnly/NodeFirst/Embedded/Minimal and
//!   the Node/Browser server packages) must keep every canonical surface row:
//!   no row is dropped, no capability resolves an invalid value, no capability
//!   is implicitly disabled (only a declared `Disabled` allowed value is
//!   explicit), no row is Stub/Missing, every variant/shell/workbench/preset
//!   group has at least one profile and every profile enables at least one
//!   FeatureCore feature.
//! - `MUST NOT` carry a hand-maintained profile, feature or capability table:
//!   the check delegates to `FeatureCore::ProfileSurfaces` and the existing
//!   generated descriptors and registry rows.
//! - `Validate_Matrix(Matrix)` recomputes the profile/capability/variant
//!   invariants from the matrix fields and returns named findings
//!   (`capability-values-valid`, `no-implicit-disabled`,
//!   `no-functionality-loss`, `variant-coverage`) for any invalid capability
//!   value, implicit disabled resolution, lost owner/surface or uncovered
//!   variant/profile; the gate calls it alongside `ProfileSurfaces::Validate`.
//! - Outcome-cached through the shared `Gate::Generation::At::Outcome_Cache`
//!   with declared inputs covering every owner the derivation reads.
//!
//! ## Limits
//!
//! - Static derivation and validation only; does not compile or run a packaged
//!   variant probe (recorded as deferred verification on task-53).

const Check: &str = "VariantCoverageCheck";

const Owner: &str = "Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs";

const Schema: &str = "land.variant-coverage-check/1";

const Inputs: &[&str] = &[
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
	"Element/Maintain/Configuration/Source/FeatureCore",
	"Element/Maintain/Configuration/Source/FeatureCore.rs",
	"Element/Maintain/FeatureCore/Source",
	"Element/Maintain/FeatureCore/Cargo.toml",
	"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
	"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor.rs",
	"Element/Maintain/Configuration/Source/Build/Resolution/Route",
	"Element/Maintain/Configuration/Source/Build/Resolution/Route.rs",
	"Element/Maintain/Configuration/Source/Template",
	"Element/Maintain/Configuration/Source/Template.rs",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Configuration.rs",
	"Element/Maintain/ConfigurationCore/Source",
	"Element/Maintain/ConfigurationCore/Cargo.toml",
	"Element/Maintain/DeriveTransport/Source",
	"Element/Maintain/DeriveTransport/Cargo.toml",
	"Element/Common/Configuration/Source/Surface",
	"Element/Common/Configuration/Source/Surface.rs",
	"Element/Common/Configuration/Source/Library.rs",
	"Element/Common/Configuration/Source/Provider",
	"Element/Common/Configuration/Source/ObjectOwnership",
	"Element/Common/Configuration/Source/Generated",
	"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
	"Target/Knowledge.redb#DerivedMainThreadProtocol",
	"Target/Knowledge.redb#DerivedSurface",
	"Target/Knowledge.redb#DerivedFeatureGraph",
	"Target/Knowledge.redb#Upstream.VSCodeProtocol",
	"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
	"Target/Knowledge.redb#Upstream.VSCodeSchema",
	".config/land/profiles.toml",
	Common::Profile::Layout::Build::GeneratedDirectory::Const,
	".vscode/land-config.json",
	"Cargo.toml",
	"Element/*/Cargo.toml",
];

fn Generator() -> String {
	format!("Maintain.Gate.VariantCoverageCheck@{Schema}")
}

fn Configuration() -> [(&'static str, &'static str); 2] {
	[("check", Check), ("schema", Schema)]
}

/// Complete declared inputs of the variant-coverage check.
pub fn Declared_Inputs() -> &'static [&'static str] { Inputs }

/// Complete semantic input digest of the variant-coverage check.
pub fn Input_Digest(LandRoot: &Path) -> String {
	crate::Gate::Complete_Inputs::Digest(LandRoot, Inputs)
}

/// Probe the cached variant-coverage pass outcome for tests and reports.
pub fn Cache_Probe(
	LandRoot: &Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Probe(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Record a passing variant-coverage outcome for tests and reports.
pub fn Cache_Record(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Record(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Evict a recorded variant-coverage outcome.
pub fn Cache_Invalidate(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Invalidate(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Validate every generated profile and variant against the canonical surface
/// rows.
///
/// # Errors
///
/// Returns one joined message listing every finding across all profiles.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Digest = Input_Digest(&LandRoot);

	let Config = Configuration();

	if let Ok(Probe) = crate::Gate::Generation::At::Outcome_Cache::Probe(
		&LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	) {
		if Probe.Is_Hit() {
			return Ok(());
		}
	}

	let Result = Check_Coverage(&LandRoot);

	match &Result {
		Ok(()) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Record(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},

		Err(_) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Invalidate(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},
	}

	Result
}

/// Recompute the profile/capability/variant invariants from the matrix fields
/// and return every named finding for a violated invariant.
pub fn Validate_Matrix(
	Matrix: &crate::FeatureCore::ProfileSurfaces::Matrix,
) -> Result<(), String> {
	let Capabilities = ::FeatureCore::Registry::Capability::Capabilities::Fn();

	let mut Findings: Vec<String> = Vec::new();

	for Profile in &Matrix.Profiles {
		for Resolution in &Profile.Capabilities {
			let Capability = Capabilities
				.iter()
				.find(|Each| Each.Name == Resolution.Name.as_str());

			let Valid = Capability
				.map(|Each| {
					Each.Values
						.iter()
						.any(|Value| *Value == Resolution.Value.as_str())
				})
				.unwrap_or(false);

			if !Valid || !Resolution.Valid {
				Findings.push(format!(
					"capability-values-valid: profile {} capability {} resolved invalid value {}",

					Profile.Profile, Resolution.Name, Resolution.Value
				));
			}

			let Allows_Disabled = Capability
				.map(|Each| {
					Each.Values.iter().any(|Value| *Value == "Disabled")
				})
				.unwrap_or(false);

			if Resolution.Value == "Disabled"
				&& (!Allows_Disabled || !Resolution.ExplicitDisabled)
			{
				Findings.push(format!(
					"no-implicit-disabled: profile {} capability {} resolves Disabled but its declared values do not allow Disabled",

					Profile.Profile, Resolution.Name
				));
			}

			if Resolution.Owner == "None"
				&& !Resolution.ExplicitDisabled
				&& Resolution.Value != "Disabled"
			{
				Findings.push(format!(
					"no-functionality-loss: profile {} capability {} loses its owner (resolved value {})",

					Profile.Profile, Resolution.Name, Resolution.Value
				));
			}
		}

		if Profile.LostSurfaces > 0
			|| Profile.MissingOrStub > 0
			|| Profile.OwnerResolved + Profile.ProfileIndependent
				!= Profile.SurfaceTotal
			|| !Profile.Ok
		{
			Findings.push(format!(
				"no-functionality-loss: profile {} lost={} missing_or_stub={} owner_resolved={} profile_independent={} surface_total={}",

				Profile.Profile,

				Profile.LostSurfaces,

				Profile.MissingOrStub,

				Profile.OwnerResolved,

				Profile.ProfileIndependent,

				Profile.SurfaceTotal
			));
		}
	}

	let Covered: usize = Matrix.Variants.iter().map(|Each| Each.Profiles).sum();

	if Matrix.Variants.is_empty()
		|| Matrix.Variants.iter().any(|Each| !Each.Ok || Each.Profiles == 0)
		|| Covered != Matrix.Profiles.len()
		|| Matrix.Profiles.iter().any(|Each| Each.EnabledFeatures == 0)
	{
		Findings.push(format!(
			"variant-coverage: variant_groups={} covered_profiles={} profiles={} featureless={}",

			Matrix.Variants.len(),

			Covered,

			Matrix.Profiles.len(),

			Matrix.Profiles.iter().filter(|Each| Each.EnabledFeatures == 0).count()
		));
	}

	if Findings.is_empty() { Ok(()) } else { Err(Findings.join("; ")) }
}

fn Check_Coverage(LandRoot: &Path) -> Result<(), String> {
	let Matrix = crate::FeatureCore::ProfileSurfaces::Matrix(LandRoot)?;

	crate::FeatureCore::ProfileSurfaces::Validate(&Matrix).map_err(|Why| {
		format!(
			"variant coverage: {Why} ({})",
			crate::FeatureCore::ProfileSurfaces::Summary(&Matrix)
		)
	})?;

	Validate_Matrix(&Matrix).map_err(|Why| {
		format!(
			"variant coverage: {Why} ({})",
			crate::FeatureCore::ProfileSurfaces::Summary(&Matrix)
		)
	})?;

	// Route-conditioned typed cells: compare every profile's capability claims
	// against its route dimensions and fail any unknown or missing cell. The
	// same findings are part of the profile-surface invariant list.
	let Route_Problems =
		crate::FeatureCore::RoutePolicy::Matrix_Problems(&Matrix.Profiles);

	if !Route_Problems.is_empty() {
		return Err(format!(
			"variant coverage: route-conditioned cells: {} ({})",
			Route_Problems.join("; "),
			crate::FeatureCore::ProfileSurfaces::Summary(&Matrix)
		));
	}

	Ok(())
}

#[cfg(test)]
mod Test {
	use super::Validate_Matrix;
	use crate::FeatureCore::ProfileSurfaces::{
		CapabilityResolution,
		Matrix,
		ProfileRow,
		VariantRow,
	};

	fn Base() -> Matrix {
		let Capabilities =
			::FeatureCore::Registry::Capability::Capabilities::Fn();

		let Capability = Capabilities
			.iter()
			.find(|Each| Each.Values.iter().all(|Value| *Value != "Disabled"))
			.or_else(|| Capabilities.first())
			.expect("a FeatureCore capability");

		let Value = Capability
			.Values
			.iter()
			.find(|Value| **Value != "Disabled")
			.copied()
			.unwrap_or(Capability.Default);

		Matrix {
			Profiles: vec![ProfileRow {
				Profile: String::from("test"),

				Base: String::from("production"),

				Reactor: false,

				Preset: String::from("production"),

				Shell: String::from("Tauri"),

				Workbench: String::from("Desktop"),

				ExtensionHost: String::from("Node"),

				Transport: String::from("TauriIPC"),

				Variant: String::from("Full"),

				Flavor: String::from("Full"),

				Capabilities: vec![CapabilityResolution {
					Name: Capability.Name.to_string(),

					Value: Value.to_string(),

					Host: "Mountain",

					Owner: "Mountain",

					Valid: true,

					ExplicitDisabled: false,
				}],

				SurfaceTotal: 1,

				OwnerResolved: 1,

				OwnerOverridden: 0,

				ProfileIndependent: 0,

				DisabledSurfaces: 0,

				LostSurfaces: 0,

				MissingOrStub: 0,

				EnabledFeatures: 1,

				ReachableFeatures: 1,

				ConformanceHooks: 0,

				Ok: true,
			}],

			Variants: vec![VariantRow {
				Variant: String::from("Full"),

				Shell: String::from("Tauri"),

				Workbench: String::from("Desktop"),

				Preset: String::from("production"),

				Profiles: 1,

				SurfaceKinds: vec![String::from("HostBoundaryIPC")],

				Ok: true,
			}],

			Rows: 1,

			CapabilityLinked: 1,

			ProfileIndependent: 0,

			SupportScore: 100.0,

			ClosureClosed: 1,

			ClosureDisabled: 0,

			ClosureGaps: 0,

			Invariants: Vec::new(),

			Findings: Vec::new(),
		}
	}

	#[test]
	fn Validate_Matrix_Refuses_Invalid_Capability_Value_Owner_And_Variant_Gaps()
	{
		let Clean = Base();

		assert!(Validate_Matrix(&Clean).is_ok());

		let mut Invalid = Clean.clone();

		Invalid.Profiles[0].Capabilities[0].Value = String::from("Bogus");

		let Error = Validate_Matrix(&Invalid)
			.expect_err("invalid capability value refused");

		assert!(Error.contains("capability-values-valid"), "{Error}");

		let mut Implicit = Clean.clone();

		Implicit.Profiles[0].Capabilities[0].Value = String::from("Disabled");

		let Error =
			Validate_Matrix(&Implicit).expect_err("implicit disabled refused");

		assert!(Error.contains("no-implicit-disabled"), "{Error}");

		let mut Lost = Clean.clone();

		Lost.Profiles[0].Capabilities[0].Owner = "None";

		let Error = Validate_Matrix(&Lost).expect_err("owner loss refused");

		assert!(Error.contains("no-functionality-loss"), "{Error}");

		let mut Lost_Row = Clean.clone();

		Lost_Row.Profiles[0].LostSurfaces = 1;

		Lost_Row.Profiles[0].Ok = false;

		let Error =
			Validate_Matrix(&Lost_Row).expect_err("lost surface refused");

		assert!(Error.contains("no-functionality-loss"), "{Error}");

		let mut Uncovered = Clean.clone();

		Uncovered.Variants.clear();

		let Error =
			Validate_Matrix(&Uncovered).expect_err("variant gap refused");

		assert!(Error.contains("variant-coverage"), "{Error}");

		let mut Featureless = Clean.clone();

		Featureless.Profiles[0].EnabledFeatures = 0;

		let Error = Validate_Matrix(&Featureless)
			.expect_err("featureless profile refused");

		assert!(Error.contains("variant-coverage"), "{Error}");
	}
}

use std::path::Path;
