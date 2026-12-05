//=============================================================================//
// File Path: Element/Maintain/Source/Function/Script.rs
//=============================================================================//
// Module: Script
//
// Brief Description: The behaviour behind each environment and release verb.
//
// WHY THIS EXISTS:
// ================
//
// A script is a decision about one tree, and every one of them needs the
// same two things: the root, and the answer to whether this run may touch
// the disk. Putting the dispatch in one place means `--dry-run` is honoured
// once for every script instead of being re-implemented per script, and a
// new script is one arm the compiler insists on rather than a second entry
// point.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every script reads the same
//   one.
// - A dry run that writes: every arm that would write returns before the
//   write when the flag is set.
// - A second spawn site: every program below reaches `Function::Command`.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Record one telemetry event over HTTP.
pub mod Capture;

/// Wipe every generated artefact so the next build regenerates.
pub mod Clean;

/// Resolve the tier environment and merge the product identity.
pub mod Environment;

/// Clean the output cache when the profile changed.
pub mod Marker;

/// List, show or validate the build profiles.
pub mod Profile;

/// The `script` verb: one script over the whole tree.
pub mod Run;

/// Sign the Tauri bundle with the Mountain entitlements.
pub mod Sign;
