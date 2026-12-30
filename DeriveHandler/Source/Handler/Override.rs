//! # DeriveHandler::Handler::Override: explicit ARRT module-to-wire pins
//!
//! ## Contract
//!
//! - `Table`: the `(Module, Wire)` pairs for ARRT handler modules whose wire is
//!   not resolved uniquely from `Store::Foundation::Vocabulary::IPC` or
//!   `Common::IPC::Channel`; every row is an explicit decision, never inferred.
//!   `Module` is the `::`-joined hierarchical module path relative to the
//!   `WindServiceHandlers` tree.
//! - `Fn(Module:&str) -> Option<&'static str>`: the pinned wire for one
//!   `::`-joined module path, or `None` when the table does not name it.
//! - `MUST` keep the pairs in the registry's wire-name order so a diff reads as
//!   a ledger (mechanism: the `Table` array).
//! - `MUST NOT` derive a wire from the path; an unlisted module returns `None`
//!   and `Extract::Join` refuses it.
//!
//! ## Limits
//!
//! - Does not check that a pinned wire is present in the dispatch arms or in
//!   the handler registry; `Test::DispatchRoutes` and the registry render
//!   remain the cross-checks.
//!
//! Because: a path-derived wire hides a handler that no vocabulary or channel
//! owns, so the fallback is made explicit and a new handler without a row
//! fails generation instead of inventing a name.

#[path = "Override/Fn.rs"]
pub mod Fn;

#[path = "Override/Table.rs"]
pub mod Table;
