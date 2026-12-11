//! # Repository: one git repository and what a pass reports about it
//!
//! ## What this is
//!
//! The shapes a maintenance pass carries from the walk to the verb that
//! prints them: the repository itself, the paths that differ, the
//! submodules it declares, and the operation the caller asked for. The
//! child modules are the relations of that entry answer.
//!
//! ## Why it exists
//!
//! Every repository verb reads the same facts before it acts, and every one
//! of them writes the same report. Naming the shapes here means the walk
//! collects values instead of borrowing the repository it opened, and the
//! dispatcher, the status report and the repair verbs all speak one
//! vocabulary.
//!
//! ## What it refuses
//!
//! - A handle: no `git2` type crosses this boundary, so a walk can collect one
//!   value without keeping a repository open.
//! - A `.git` path: a repository is addressed by the work tree a person edits,
//!   never by the directory inside it.
//! - A rendering: a kind is a closed set of variants, so the verb that prints
//!   one decides how it reads.
//! - Behaviour: no function, no file read and no process spawn live here.
//!
//! Exports: `Struct`, the entry shape; its relations are the child modules.

use std::path::PathBuf;

pub mod Absorb;

pub mod Advance;

pub mod Branch;

pub mod Change;

pub mod CommitGraph;

pub mod Configure;

pub mod Credentials;

pub mod Current;

pub mod Default;

pub mod Depth;

pub mod Garbage;

pub mod GitHub;

pub mod Handle;

pub mod Hooks;

pub mod Identity;

pub mod Init;

pub mod License;

pub mod Merge;

pub mod Modules;

pub mod Open;

pub mod Origin;

pub mod Outcome;

pub mod Pin;

pub mod PruneRemote;

pub mod Rebase;

pub mod Remote;

pub mod Rename;

pub mod Report;

pub mod Reset;

pub mod Run;

pub mod Save;

pub mod Scope;

pub mod Setting;

pub mod Short;

pub mod Status;

pub mod Submodule;

pub mod Submodules;

pub mod Sync;

pub mod Transport;

pub mod Tree;

pub mod URL;

pub mod Upstream;

pub mod Verb;

/// The work tree of one repository and the name a report prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The resolved work tree, never the `.git` directory.
	pub Path:PathBuf,

	/// The directory name of the work tree.
	pub Name:String,
}
