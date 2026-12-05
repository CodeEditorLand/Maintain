//! # Script::Verb: the closed set of script operations
//!
//! ## What this is
//!
//! The six scripts the `Script` command dispatches: the profile selector,
//! the tier environment, the output-cache marker, the generated-artefact
//! wipe, the telemetry capture and the bundle signer.
//!
//! ## Why it exists
//!
//! A maintainer types one of these, and every one of them is a script the
//! build used to source. Every one also needs the same two things: the
//! root, and the answer to whether this run may touch the disk. Naming them
//! as variants means `--DryRun` is honoured by one dispatcher instead of
//! being re-implemented per script, and the help text is this set rather
//! than a list kept beside it.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A second list: the dispatcher matches this enum exhaustively.
//! - A lowercase command value: every variant states its `#[value(name)]`,
//!   so the command surface is PascalCase like the rest of `Maintain`.
//! - Behaviour: an operation names what to run, never how.

use clap::ValueEnum;

/// One script operation the `Script` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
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
}
