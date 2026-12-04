//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git.rs
//=============================================================================//
// Module: Git
//
// Brief Description: Every git operation the maintenance pass needs.
//
// WHY THIS EXISTS:
// ================
//
// The maintenance pass inspects and repairs a tree of repositories: one
// root, every submodule it declares, and every submodule those declare.
// Each verb below answers one question about that tree, and each one starts
// from the same walk, so the walk is a module of its own rather than a
// preamble copied into six verbs.
//
// libgit2 covers almost all of it. Where it does not, the module says so in
// its own doc and reaches the command seam, so the places that shell out
// are the places a reader is told about, not the places found later.
//
// WHAT IT REFUSES:
// ================
//
// - A second definition of the tree: `Tree` decides what "the repositories
//   of this tree" means, and every verb iterates it.
// - A silent subprocess: a module that cannot use libgit2 opens with
//   `Placeholder` and names the libgit2 function that would retire it.
// - A verb that writes without saying what it would do: every write takes
//   `DryRun` and returns the line it would have printed.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Move an embedded `.git` directory into `.git/modules`.
pub mod Absorb;

/// Write the commit-graph cache.
pub mod CommitGraph;

/// Pack loose objects and expire unreachable ones.
pub mod Garbage;

/// Point a repository at its tracked `.githooks`.
pub mod Hooks;

/// Discover a repository and name its work tree.
pub mod Open;

/// Turn a seam result into the one line a verb prints.
pub mod Outcome;

/// Drop remote-tracking references the remote no longer has.
pub mod PruneRemote;

/// The `repository` verb: one operation over the whole tree.
pub mod Run;

/// Collect every changed path in one repository.
pub mod Status;

/// Enumerate the submodules one repository declares.
pub mod Submodules;

/// Copy `.gitmodules` URLs into the repository configuration.
pub mod Sync;

/// The repositories of a tree, root first.
pub mod Tree;
