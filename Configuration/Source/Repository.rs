//! # Repository: one git repository and what a pass reports about it
//!
//! ## Contract
//!
//! - `Struct { Path, Name }`: the work tree path (never the `.git` directory)
//!   and the directory name a report prints.
//! - `MUST NOT` cross a `git2` handle: no `git2` type is held here (mechanism:
//!   type - only `PathBuf` and `String`).
//! - `MUST NOT` contain behaviour: no function, file read or process spawn
//!   lives here.
//!
//! ## Limits
//!
//! - Does not guarantee `Path` is canonicalised; the caller supplies it.
//! - Does not render a repository; verbs own printing.
//! - Child modules own every repository operation and relation.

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

pub mod Hook;

pub mod Identity;

pub mod Init;

pub mod License;

pub mod Merge;

pub mod Module;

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
