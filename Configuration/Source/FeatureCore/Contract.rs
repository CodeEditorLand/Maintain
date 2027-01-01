//! # FeatureCore::Contract: paths, schema tags and versions of the unified core
//!
//! ## Contract
//!
//! - `MUST` hold the domain version, domain ID, schema tags and every
//!   repository-relative path the core reads or emits as constants.
//! - `MUST NOT` hold parsing or decision logic; the sibling modules own it.
//!
//! ## Limits
//!
//! - Paths are repository-relative and forward-slashed; `Join` splits on `/` so
//!   the same spelling works on Windows and POSIX.

use std::path::{Path, PathBuf};

/// Bump when a semantic change alters the emitted core or certificate.
pub const Version:&str = "feature-core/4";

/// Domain ID registered with `Hosted::Derivation::Domain`.
pub const DomainID:&str = "Maintain.FeatureCore";

/// Schema tag of the canonical core row set (typed projections/certificate).
pub const Schema:&str = "land.feature-core/1";

/// Schema tag of the canonical feature graph projection.
pub const GraphSchema:&str = "land.feature-graph/1";

/// Schema tag of one per-profile feature snapshot manifest.
pub const SnapshotSchema:&str = "land.feature-snapshot/1";

/// Generated artifact directory, relative to the Land root.
pub const ArtifactDirectory:&str = ".config/land/generated/feature-core";

/// Generated Rust runtime table consumed by Mountain diagnostics and the typed
/// runtime capability API (`Generated_FeatureCore::Runtime`).
pub const RuntimeModule:&str =
	"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs";

/// Generated TypeScript defines compatibility projection consumed by Sky/Wind.
pub const DefinesModule:&str =
	"Element/Sky/Source/Generated/FeatureCore/Defines.ts";

/// Generated Common TypeScript runtime capability API consumed by every
/// TypeScript Element through `@codeeditorland/common/Generated`.
pub const RuntimeTypeScriptModule:&str =
	"Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts";

/// Generated compact Common TypeScript capability/tier vocabulary consumed by
/// constant-only consumers such as Wind's Tauri main-process tier modules;
/// `Runtime.ts` re-exports it so existing imports keep working.
pub const CapabilityTypeScriptModule:&str =
	"Element/Common/TypeScript/Generated/FeatureCore/Capability.ts";

/// Generated Rust Rust-eligible service plan consumed by Mountain diagnostics
/// and follow-up tracking (`FeatureCore::ServicePlan`).
pub const ServicePlanModule:&str =
	"Element/Mountain/Configuration/Generated/FeatureCore/ServicePlan.rs";

/// Generated Common TypeScript Rust-eligible service plan projection.
pub const ServicePlanTypeScriptModule:&str =
	"Element/Common/TypeScript/Generated/FeatureCore/ServicePlan.ts";

/// Generated profile-parameterized Surface policy matrix consumed by
/// Mountain (`FeatureCore::ProfileSurfaces`).
pub const ProfileSurfacesModule:&str =
	"Element/Mountain/Configuration/Generated/FeatureCore/ProfileSurfaces.rs";

/// Generated Common TypeScript profile-parameterized Surface policy matrix.
pub const ProfileSurfacesTypeScriptModule:&str =
	"Element/Common/TypeScript/Generated/FeatureCore/ProfileSurfaces.ts";

/// Generated profile descriptor projection consumed by Maintain's build
/// resolver (`Template::Profiles::Project` owns the writer; the graph lists it
/// so every consumer projection is declared once).
pub const ProfileDescriptorsModule:&str =
	".config/land/generated/Profile_Descriptors.rs";

/// Every consumer projection generated from (or reading) the canonical
/// feature graph: `(Key, Path, Consumer, Format, Producer)`.
pub const Projections:&[(&str, &str, &str, &str, &str)] = &[
	(
		"Mountain.FeatureCore.Manifest",

		RuntimeModule,

		"Mountain",

		"Rust",

		"Maintain.FeatureCore",
	),

	(
		"Sky.FeatureCore.Defines",

		DefinesModule,

		"Sky",

		"TypeScript",

		"Maintain.FeatureCore",
	),

	(
		"Common.FeatureCore.Capability",

		CapabilityTypeScriptModule,

		"Common",

		"TypeScript",

		"Maintain.FeatureCore",
	),

	(
		"Common.FeatureCore.Runtime",

		RuntimeTypeScriptModule,

		"Common",

		"TypeScript",

		"Maintain.FeatureCore",
	),

	(
		"Mountain.FeatureCore.ServicePlan",

		ServicePlanModule,

		"Mountain",

		"Rust",

		"Maintain.FeatureCore",
	),

	(
		"Common.FeatureCore.ServicePlan",

		ServicePlanTypeScriptModule,

		"Common",

		"TypeScript",

		"Maintain.FeatureCore",
	),

	(
		"Mountain.FeatureCore.ProfileSurfaces",

		ProfileSurfacesModule,

		"Mountain",

		"Rust",

		"Maintain.FeatureCore",
	),

	(
		"Common.FeatureCore.ProfileSurfaces",

		ProfileSurfacesTypeScriptModule,

		"Common",

		"TypeScript",

		"Maintain.FeatureCore",
	),

	(
		"Maintain.ProfileDescriptors",

		ProfileDescriptorsModule,

		"Maintain",

		"Rust",

		"Maintain.Template.Profiles",
	),

	(
		"Store.FeatureGraph",

		"Target/Knowledge.redb",

		"LibraryStore::Derived::FeatureGraph",

		"DerivedRows",

		"Maintain.FeatureCore",
	),
];

/// Inputs hashed into the engine fingerprint, in a fixed order.
pub const FingerprintFiles:&[&str] = &[
	".config/land/profiles.toml",

	".config/land/generated/pairings.toml",

	".config/land/generated/Profile_Descriptors.rs",

	"Element/Mountain/Cargo.toml",

	"Element/Rest/Cargo.toml",

	"Element/Maintain/Cargo.toml",

	"Element/Air/Cargo.toml",

	"Element/Common/Configuration/Source/Surface.rs",

	"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
];

/// Inputs hashed into the engine fingerprint as directories, in a fixed order.
pub const FingerprintDirectories:&[&str] = &[
	".config/land/generated/profiles",

	"Element/Maintain/Configuration/Source/FeatureCore",

	"Element/Maintain/FeatureCore/Source",

	"Element/Maintain/DeriveTransport/Source",

	"Element/Common/Configuration/Source/Surface",

	"Element/Common/Configuration/Source/Provider",

	"Element/Common/Configuration/Source/ObjectOwnership",

	"Element/Common/Configuration/Source/Generated",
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

/// Collect every file below one fingerprint directory as sorted
/// repository-relative forward-slashed paths.
///
/// # Errors
///
/// Returns a message naming the directory when it cannot be read.
pub fn Directory_Files(
	Root:&Path,

	Relative:&str,
) -> Result<Vec<String>, String> {

	let Directory = Join(Root, Relative);

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions:&[],

		Suffixes:&[],

		Skip_Directories:&[],

		Skip_Directory_Prefix:&[],

		Skip_File:None,

		Excluded:&[],

		Root:None,

		Max_Bytes:None,

		Follow_Links:true,

		Refuse_Errors:true,
	};

	let mut Files:Vec<PathBuf> =
		Hosted::Scan::Files::Try(&Directory, &Options)?;

	Files.sort();

	Ok(Files
		.into_iter()
		.map(|At| Hosted::Path::Relative_Or::Fn(Root, &At))
		.collect())
}
