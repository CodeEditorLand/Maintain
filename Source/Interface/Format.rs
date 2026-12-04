//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Format.rs
//=============================================================================//
// Module: Format
//
// Brief Description: What a formatting pass reads, and what it reports.
//
// WHY THIS EXISTS:
// ================
//
// A formatting pass has one input and one output, and both are lists: the
// files the walk found with the pass that owns each one, and the result of
// every pass that ran. Naming them as values means `--dry-run` prints the
// same list the run would work through, and the summary a reader sees is
// the outcomes the pass recorded rather than a second tally kept beside
// them.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: no walk, no file read and no process spawn lives here.
// - A path spelling: a target carries the file the walk resolved, so no
//   verb re-derives a location from the root.
// - A third state: a pass either changed a file, skipped it, or left it
//   alone, and `Outcome` holds all three.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The closed set of passes, and the vocabulary `--only` takes.
pub mod Kind;

/// The record of one pass over one file.
pub mod Outcome;

/// Everything one run found and everything it did.
pub mod Report;

/// One file and the one pass that owns it.
pub mod Target;
