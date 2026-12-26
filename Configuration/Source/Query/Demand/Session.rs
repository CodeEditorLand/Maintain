//! # Query::Demand::Session: one pinned upstream repository and its memoized lowerings
//!
//! ## Contract
//!
//! - `Struct`: the opened upstream repository, the validated pinned commit, the
//!   Salsa database that memoises lowerings and the interned source inputs
//!   keyed by `(scope, type)`.
//! - `Open::Fn(Editor, Revision) -> Result::Type<Self>`: opens the pinned
//!   upstream repository; nothing is read from the tree until a demand asks.
//! - `Read::Fn(&self, Locator) -> Result::Type<String>`: reads one pinned blob
//!   under `src/` ending in `.ts`.
//! - `Evaluate::Fn(&self, Request, Name) -> Result::Type<Reply>`: answers one
//!   named demand by lowering its type through
//!   `Derive::Editor::Extract::Projection::Fn::Fn` inside a tracked Salsa
//!   function.
//!
//! ## Limits
//!
//! - Does not resolve the import closure; a module carrying an import is
//!   refused.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//!
//! Schema index: `Session` declares its struct and its three method leaves.

pub mod Evaluate;

pub mod Open;

pub mod Read;

/// One pinned upstream repository and its memoized lowerings.
pub struct Struct {

	/// The opened upstream repository.
	Repository:Repository,

	/// The validated pinned commit.
	Revision:Oid,

	/// The Salsa database that memoises lowerings.
	Store:Store::Inventory::Query::Database::Store::Struct,

	/// The interned source inputs, keyed by `(scope, type)`.
	Inputs:RefCell<BBTreeMap<(String, String), SourceInput::Struct>>,
}

use std::cell::RefCell;

use bbtree::unsync::BBTreeMap;

use git2::{Oid, Repository};

use super::Evaluation::SourceInput;
