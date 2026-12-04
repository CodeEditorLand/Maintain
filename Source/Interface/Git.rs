//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Git.rs
//=============================================================================//
// Module: Git
//
// Brief Description: What a repository reports about itself.
//
// WHY THIS EXISTS:
// ================
//
// A maintenance pass over a tree of repositories has to carry facts from
// the walk to the verb that prints them: which repository, which paths
// differ, which submodules it declares, which operation the caller asked
// for. Those shapes outlive any one verb and every verb reads or writes
// them, so they live here rather than beside one caller.
//
// WHAT IT REFUSES:
// ================
//
// - A handle: no `git2` type crosses this boundary. A value names an
//   address a verb re-opens, so a walk can collect one without borrowing
//   the repository it came from.
// - Behaviour: no function, no file read and no process spawn.
// - A rendering: a kind is a closed set of variants, not a string, so the
//   verb that prints one decides how it reads.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// One path a repository reports as different, and which kind it is.
pub mod Change;

/// Everything one repository reports about itself.
pub mod Report;

/// One repository, named by its work tree.
pub mod Repository;

/// One submodule a repository declares.
pub mod Submodule;

/// One repository operation the verb can dispatch.
pub mod Verb;
