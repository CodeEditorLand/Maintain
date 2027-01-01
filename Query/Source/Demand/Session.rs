//! # Query::Demand::Session: one pinned upstream repository and its memoized lowerings
//!
//! ## Contract
//!
//! - `DemandSession`: the opened upstream repository, the validated pinned
//!   commit, the Salsa database that memoises lowerings and the interned source
//!   inputs keyed by `(scope, type)`.
//! - `Open::Fn(Editor, Revision) -> Result::ContractResultType<Self>`: opens
//!   the pinned upstream repository; nothing is read from the tree until a
//!   demand asks.
//! - `Read::Fn(&self, Locator) -> Result::ContractResultType<String>`: reads
//!   one pinned blob under `src/` ending in `.ts`.
//! - `Imported::Fn(&self, Locator, Text) ->
//!   Result::ContractResultType<Vec<Dependency>>`: resolves the class imports
//!   of one pinned module at the same revision, dependencies first, including
//!   default, namespace and re-exported types and types reachable only through
//!   an import cycle.
//! - `Evaluate::Fn(&self, Request, Name) -> Result::ContractResultType<Reply>`:
//!   answers one named demand by lowering its type and import closure through
//!   `DeriveEditor::Editor::Extract::Projection::Fn::Fn` inside a tracked Salsa
//!   function.
//!
//! ## Limits
//!
//! - Resolves exported classes and enums through relative imports and bare
//!   specifiers that name an existing pinned blob below `src/`; an external
//!   package, an imported interface, constant or function, and a local alias
//!   that renames a type are skipped.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//!
//! Schema index: `Session` declares its struct and its four method leaves.

pub mod Evaluate;

pub mod Imported;

pub mod Open;

pub mod Read;

/// One pinned upstream repository and its memoized lowerings.
pub struct DemandSession {
	/// The opened upstream repository.
	Repository: Repository,

	/// The validated pinned commit.
	Revision: Oid,

	/// The Salsa database that memoises lowerings.
	Store: Store::Inventory::Query::Database::Store::DatabaseStoreRow,

	/// The interned source inputs, keyed by `(scope, type)`.
	Inputs: RefCell<
		BBTreeMap<(String, String), SourceInput::EvaluationSourceInput>,
	>,
}

use std::cell::RefCell;

use bbtree::unsync::BBTreeMap;
use git2::{Oid, Repository};

use super::Evaluation::SourceInput;
