//=============================================================================//
// File Path: Element/Maintain/Source/Interface.rs
//=============================================================================//
// Module: Interface
//
// Brief Description: The value types every maintenance verb shares.
//
// WHY THIS EXISTS:
// ================
//
// A verb decides nothing about what a policy, a command result or a report
// looks like. Those shapes are data, they outlive any one verb, and every
// verb in this crate reads or writes them. Keeping them in one place means
// a later verb adds behaviour without adding a type.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: no function, no process spawn and no file read lives here.
// - Defaults: a type states a shape, never the value Land ships with.
// - Vocabulary beyond the policy file: a field exists because the policy
//   file or a command result needs it, not because a verb found it handy.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The one error type and the crate-wide result alias.
pub mod Error;

/// The captured result of one external command.
pub mod Command;

/// The resolved dependency policy and the types it is built from.
pub mod Policy;

/// What a repository reports about itself.
pub mod Git;

/// One declared dependency file and the entries it holds.
pub mod Manifest;

/// What one update run decided, and everything it refused.
pub mod Plan;

/// The tooling the update pass cannot work without.
pub mod Require;

/// The formatting pass: what it reads and what it reports.
pub mod Format;

/// The values the code generators read and write.
pub mod Codegen;

/// The values the environment and release scripts share.
pub mod Script;

/// One release: the version, its crates and its notes.
pub mod Release;

/// One manifest as the inventory reports it.
pub mod List;

/// One tree copied into another, and what would change.
pub mod Transfer;

/// The verbs the `update` command dispatches.
pub mod Update;

