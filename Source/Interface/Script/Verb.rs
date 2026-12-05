//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Script/Verb.rs
//=============================================================================//
// Module: Verb
//
// Brief Description: The closed set of script operations.
//
// WHY THIS EXISTS:
// ================
//
// A maintainer types one of these, and every one of them is a script the
// build used to source: the profile selector, the tier environment, the
// output-cache marker, the generated-artefact wipe, the telemetry capture
// and the bundle signer. Naming them as variants means `--dry-run` is
// honoured by one dispatcher instead of being re-implemented per script,
// and the help text is the set rather than a list kept beside it.
//
// WHAT IT REFUSES:
// ================
//
// - A free-form name: the parser accepts only these variants.
// - A second list: the dispatcher matches this enum exhaustively.
// - Behaviour: an operation names what to run, never how.
//=============================================================================//

use clap::ValueEnum;

/// One script operation the `script` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Verb {
	/// List, show or validate the build profiles.
	Profile,

	/// Resolve the tier environment and merge the product identity.
	Environment,

	/// Clean the output cache when the profile changed.
	Marker,

	/// Wipe every generated artefact so the next build regenerates.
	Clean,

	/// Record one telemetry event over HTTP.
	Capture,

	/// Sign the Tauri bundle with the Mountain entitlements.
	Sign,
}
