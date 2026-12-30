//! # Gate::Check::Surface::Variant_Coverage_Check: every build variant/profile keeps full Surface coverage
//!
//! ## Contract
//!
//! - `Fn`: derives the profile-parameterized surface matrix through
//!   `FeatureCore::ProfileSurfaces::Matrix` (which resolves every generated
//!   profile from `FeatureCore::Resolve::All` + `Build::Resolution::Profile_Descriptor::All`
//!   and projects the canonical `SurfaceDescriptor` rows through the shared
//!   `Common::Surface::Closure` helpers) and validates it through
//!   `FeatureCore::ProfileSurfaces::Validate`.
//! - Every generated profile (all 96: base and `-reactor`; Tauri/Electron/
//!   Browser/Node shells; Mountain Full/RustOnly/NodeFirst/Embedded/Minimal and
//!   the Node/Browser server packages) must keep every canonical surface row:
//!   no row is dropped, no capability resolves an invalid value, no capability
//!   is implicitly disabled (only a declared `Disabled` allowed value is
//!   explicit), no row is Stub/Missing, every variant/shell/workbench/preset group has at
//!   least one profile and every profile enables at least one FeatureCore
//!   feature.
//! - `MUST NOT` carry a hand-maintained profile, feature or capability table:
//!   the check delegates to `FeatureCore::ProfileSurfaces` and the existing
//!   generated descriptors and registry rows.
//! - Outcome-cached through the shared `Gate::Generation::At::Outcome_Cache`
//!   with declared inputs covering every owner the derivation reads.
//!
//! ## Limits
//!
//! - Static derivation and validation only; does not compile or run a packaged
//!   variant probe (recorded as deferred verification on task-53).

const Check:&str = "VariantCoverageCheck";

const Owner:&str =
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs";

const Schema:&str = "land.variant-coverage-check/1";

const Inputs:&[&str] = &[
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
	".config/land/generated",
	".vscode/land-config.json",
	"Cargo.toml",
	"Element/*/Cargo.toml",
];

fn Generator() -> String { format!("Maintain.Gate.VariantCoverageCheck@{Schema}") }

fn Configuration() -> [(&'static str, &'static str); 2] {
	[("check", Check), ("schema", Schema)]
}

/// Complete declared inputs of the variant-coverage check.
pub fn Declared_Inputs() -> &'static [&'static str] { Inputs }

/// Complete semantic input digest of the variant-coverage check.
pub fn Input_Digest(LandRoot:&Path) -> String {
	crate::Gate::Complete_Inputs::Digest(LandRoot, Inputs)
}

/// Probe the cached variant-coverage pass outcome for tests and reports.
pub fn Cache_Probe(
	LandRoot:&Path,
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
pub fn Cache_Record(LandRoot:&Path) -> bool {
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
pub fn Cache_Invalidate(LandRoot:&Path) -> bool {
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

/// Validate every generated profile and variant against the canonical surface rows.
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

fn Check_Coverage(LandRoot:&Path) -> Result<(), String> {
	let Matrix = crate::FeatureCore::ProfileSurfaces::Matrix(LandRoot)?;

	crate::FeatureCore::ProfileSurfaces::Validate(&Matrix).map_err(|Why| {
		format!(
			"variant coverage: {Why} ({})",
			crate::FeatureCore::ProfileSurfaces::Summary(&Matrix)
		)
	})
}

use std::path::Path;
