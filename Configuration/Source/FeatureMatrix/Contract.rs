//! # FeatureMatrix::Contract: paths, versions and the fact tables of the matrix
//!
//! ## Contract
//!
//! - `MUST` hold the domain version, the domain ID and every
//!   repository-relative path the matrix reads as constants.
//! - `MUST NOT` hold parsing or decision logic; the sibling modules own it.
//!
//! ## Limits
//!
//! - Paths are repository-relative and forward-slashed; `Join` splits on `/` so
//!   the same spelling works on Windows and POSIX.

use std::path::{Path, PathBuf};

/// Bump when a semantic change alters the emitted matrix or certificate.
pub const Version:&str = "feature-matrix/1";

/// Domain ID registered with `Hosted::Derivation::Domain`.
pub const DomainID:&str = "Maintain::FeatureMatrix";

/// Generated artifact directory, relative to the Land root.
pub const ArtifactDirectory:&str = ".config/land/generated/feature-matrix";

/// Mountain's Cargo manifest: the `[features]` table every profile targets.
pub const MountainManifest:&str = "Element/Mountain/Cargo.toml";

/// Mountain's authored Rust source tree: where `cfg(feature = "...")` gates
/// live.
pub const MountainSource:&str = "Element/Mountain/Configuration/Source";

/// Generated Rest fact tree (the parsed VS Code knowledge).
pub const FactsDirectory:&str = "Element/Rest/Generated/Fact";

/// Fact tables joined into the matrix counts, required in every fact snapshot.
/// `schemas.json` (105 MB) and `consumers.json` are deliberately excluded from
/// the count map: the former is a payload schema corpus, the latter an edge
/// list already covered by the service graph.
pub const FactTables:&[&str] = &[
	"services",
	"channels",
	"commands",
	"extensionpoints",
	"vscode-api",
	"conditions",
	"keybindings",
	"menus",
	"surfaces",
	"proxies",
	"statefamilies",
	"mined",
];

/// Fact tables that plain `Rest Fact` does not emit (only `Rest Service Server
/// Fact` does). When absent the matrix records a count of 0 and reports a
/// non-fatal `optional-fact-absent:<table>` gap — no rows are fabricated. When
/// present the table is parsed and counted exactly like a required table; a
/// malformed optional table is still an error.
pub const OptionalFactTables:&[&str] = &["packages"];

/// Fact tables whose rows carry a `Side` (`browser`/`node`/`both`/`unknown`).
pub const SidedTables:&[&str] = &["services", "channels", "commands"];

/// Inputs hashed into the engine fingerprint, in a fixed order. Every direct
/// file the derivation reads is listed here (the profile environments and the
/// fact tables are expanded as directories).
pub const FingerprintFiles:&[&str] = &[
	".config/land/profiles.toml",
	".config/land/generated/pairings.toml",
	".config/land/generated/Profile_Descriptors.rs",
	"Element/Mountain/Cargo.toml",
	"Element/Maintain/Configuration/Source/Codegen/Output/Tier/Table/Capabilities.rs",
	"Element/Maintain/Configuration/Source/Codegen/Output/Tier/CargoFeatures.rs",
];

/// Inputs hashed into the engine fingerprint as directories, in a fixed order.
pub const FingerprintDirectories:&[&str] =
	&[".config/land/generated/profiles", "Element/Rest/Generated/Fact"];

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
/// The fingerprint, the certificate input rows and the provenance freshness
/// check all use this one listing so the derived key and the recorded digests
/// can never disagree about which files belong to the directory.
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
