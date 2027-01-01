//! # FeatureCoverage::Contract: paths, versions and the inputs of the coverage view
//!
//! ## Contract
//!
//! - `MUST` hold the schema tag, domain id, view version, artifact directory,
//!   the coverage matrix path and every repository-relative fingerprint input
//!   as constants.
//! - `MUST NOT` hold parsing or classification logic; `Maintain`'s
//!   `FeatureCoverage::Derive`/`Render`/`Validate` own it.
//!
//! ## Limits
//!
//! - Paths are repository-relative and forward-slashed; `Join` splits on `/` so
//!   the same spelling works on Windows and POSIX.

use std::path::{Path, PathBuf};

/// Schema tag of the coverage view and its certificate.
pub const Schema:&str = "Land.FeatureCoverage/1";

/// Bump when a semantic change alters the view, cells or certificate.
pub const Version:&str = "feature-coverage/1";

/// Domain ID registered with `Hosted::Derivation::Domain`.
pub const DomainID:&str = "Maintain.FeatureCoverage";

/// Generated artifact directory, relative to the Land root.
pub const ArtifactDirectory:&str = ".config/land/generated/feature-coverage";

/// The generated coverage matrix document, relative to the Land root.
pub const MatrixPath:&str = "Documentation/GitHub/VSCode-API-Coverage-Matrix.md";

/// Upstream fact tables the taxonomy reads, by store family name.
pub const Upstream_Families:&[&str] = &[
	"FeatureArea",

	"ContributionMeta",

	"ContributionExtension",

	"ContributionWorkbenchModule",

	"ContributionView",

	"ContributionConfigurationKey",

	"VSCodeAPI",

	"VSCodeDTSSurface",

	"Command",

	"Channel",

	"Service",

	"Menu",

	"Keybinding",
];

/// Derived row kinds the classification reads, by store kind name.
pub const Derived_Kinds:&[&str] = &[
	"Surface",

	"Protocol",

	"MainThreadProtocol",

	"Container",
];

/// Direct files hashed into the engine fingerprint, in a fixed order.
pub const FingerprintFiles:&[&str] = &[
	"Element/Maintain/FeatureCoverage/Cargo.toml",

	"Element/Maintain/Configuration/Source/FeatureCoverage.rs",

	"Element/Rest/Configuration/Source/Fact/Upstream/FeatureArea/Fn.rs",

	"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

	"Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",
];

/// Directories hashed into the engine fingerprint, in a fixed order.
pub const FingerprintDirectories:&[&str] = &[
	"Element/Maintain/FeatureCoverage/Source",

	"Element/Maintain/Configuration/Source/FeatureCoverage",

	"Element/Rest/Configuration/Source/Fact/Upstream/FeatureArea",

	"Element/Common/Configuration/Source/Disable",

	"Element/Rest/Configuration/Source/Exclude",
];

/// Join a repository-relative, forward-slashed path onto the Land root.
pub fn Join(Root:&Path, Relative:&str) -> PathBuf {

	let mut Out = Root.to_path_buf();

	for Part in Relative.split('/') {
		if !Part.is_empty() {
			Out.push(Part);
		}
	}

	Out
}
