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
pub const Version:&str = "feature-core/3";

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
];

/// Inputs hashed into the engine fingerprint as directories, in a fixed order.
pub const FingerprintDirectories:&[&str] = &[
	".config/land/generated/profiles",
	"Element/Maintain/Configuration/Source/FeatureCore",
	"Element/Maintain/FeatureCore/Source",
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
	fn Walk(At:&Path, Out:&mut Vec<PathBuf>) -> Result<(), String> {
		let Entries = std::fs::read_dir(At)
			.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Walk(&Path, Out)?;
			} else if Path.is_file() {
				Out.push(Path);
			}
		}

		Ok(())
	}

	let Directory = Join(Root, Relative);

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Directory, &mut Files)?;

	Files.sort();

	Ok(Files
		.into_iter()
		.map(|At| {
			At.strip_prefix(Root)
				.unwrap_or(&At)
				.to_string_lossy()
				.replace('\\', "/")
		})
		.collect())
}
