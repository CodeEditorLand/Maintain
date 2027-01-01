//! # Script::Contract::Verb: the closed set of script operations
//!
//! ## Contract
//!
//! - `ContractVerbEnumType`: the eight script operations the `Script` command
//!   dispatches: profile, environment, marker, clean, capture, sign, notarize
//!   and updater.
//! - `MUST` declare a PascalCase `#[value(name)]` on every variant, so the
//!   command surface is PascalCase like the rest of `Maintain`.
//! - Refuses a free-form name: clap parses only the declared `ValueEnum`
//!   variants (mechanism: `ValueEnum` derive).
//! - Refuses a second list: the dispatcher matches this enum exhaustively
//!   (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Names an operation only; it never says how the operation runs or whether
//!   it may touch the disk.
//! - Nothing at this level: declaration file; the `Script` command owns
//!   dispatch and `--DryRun`.

/// One script operation the `Script` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ContractVerbEnumType {
	/// List, show or validate the build profiles.
	#[value(name = "Profile")]
	Profile,

	/// Resolve the tier environment and merge the product identity.
	#[value(name = "Environment")]
	Environment,

	/// Clean the output cache when the profile changed.
	#[value(name = "Marker")]
	Marker,

	/// Wipe every generated artefact so the next build regenerates.
	#[value(name = "Clean")]
	Clean,

	/// Record one telemetry event over HTTP.
	#[value(name = "Capture")]
	Capture,

	/// Sign the Tauri bundle with the Mountain entitlements.
	#[value(name = "Sign")]
	Sign,

	/// Notarize and staple the built macOS bundle.
	#[value(name = "Notarize")]
	Notarize,

	/// Sign the updater artefacts and write the update manifest.
	#[value(name = "Updater")]
	Updater,
}

use clap::ValueEnum;
