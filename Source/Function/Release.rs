//=============================================================================//
// File Path: Element/Maintain/Source/Function/Release.rs
//=============================================================================//
// Module: Release
//
// Brief Description: Cut a version: read the tree, then write it once.
//
// WHY THIS EXISTS:
// ================
//
// A release is three steps in a fixed order: read every manifest that
// states a version, read the history the changelog comes from, and write
// the new version only when the caller asked for a write. Keeping the three
// beside each other means the plan a dry run prints is built by the same
// two readers the applied run uses, so the two can never describe different
// releases.
//
// WHAT IT REFUSES:
// ================
//
// - A write without a decision: every module here takes the flag and the
//   verb refuses the write when the flag is absent.
// - A second spawn site: no module below starts a program; the version is
//   computed and written in process.
// - A guessed version: the version arrives from the caller.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Read every manifest that states a version, and write the new one.
pub mod Bump;

/// Assemble the changelog entries the history holds between two revisions.
pub mod Notes;

/// The `release` verb: print the plan, write only with `--apply`.
pub mod Plan;
