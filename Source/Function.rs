//=============================================================================//
// File Path: Element/Maintain/Source/Function.rs
//=============================================================================//
// Module: Function
//
// Brief Description: The behaviour behind each maintenance verb.
//
// WHY THIS EXISTS:
// ================
//
// A verb is a decision, and a decision needs a place that is not a type
// definition and not a constant. Every file below answers one question
// Land has to ask itself - where the root is, what the policy resolves to,
// how a program is run - so a later verb composes answers instead of
// restating them.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: `Command` is the only module allowed to start a
//   program, and every other module here calls it.
// - Hidden state: a function reads its inputs and the disk, never a
//   process-wide mutable cache.
// - A verb's own policy reading: `Policy` is the only module that opens
//   `Policy.json`.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Run an external program: the one seam that starts a process.
pub mod Command;

/// Render the one-line summary the `policy` verb prints.
pub mod Describe;

/// The formatting pass, one question per file.
pub mod Format;

/// The behaviour behind each code-generation verb.
pub mod Codegen;

/// The behaviour behind each environment and release verb.
pub mod Script;

/// The behaviour behind the release verb.
pub mod Release;

/// The behaviour behind the integration plan.
pub mod Integration;

/// The behaviour behind the manifest inventory.
pub mod List;

/// The behaviour behind the test wrapper.
pub mod Test;

/// The behaviour behind the tree transfer.
pub mod Transfer;

/// The behaviour behind the diagnostic dump.
pub mod Debug;

/// Every git operation the maintenance pass needs.
pub mod Git;

/// Read and rewrite the versions a manifest declares.
pub mod Manifest;

/// Read `Policy.json` and resolve it into a complete policy.
pub mod Policy;

/// Resolve the Land root that every path is relative to.
pub mod Root;

/// The manifests the policy lets the update pass see.
pub mod Scope;

/// Decide and carry out the dependency update of the tree.
pub mod Update;
