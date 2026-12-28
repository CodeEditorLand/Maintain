//! # LibraryMaintain::Test::Knowledge::Sync: the Sync facts read from pinned source
//!
//! ## Contract
//!
//! - `Channel` / `RouteTable` / `Define` / `Stub`: the syntax-aware extractors
//!   read the pinned Common tables and return the rows the Sync mirrors render
//!   (`RouteTable` returns the `Alias`, `Predicate`, `Tier` and `Swallow`
//!   rows).
//! - `Handler`: a synthetic `pub async fn handle_*` fixture yields one record
//!   with its derived wire name; private and non-async spellings are ignored.
//! - `SkyChannel`: the Rust emit reader resolves string literals,
//!   `SkyEvent::Enum::<Variant>.AsStr()` through the event table, `emit_to`
//!   channel arguments (the second argument after the target), `LogSkyEmit`
//!   channel arguments, local `let` bindings, module `const` bindings and
//!   `match` expressions (one row per arm); `Join` folds both sides into one
//!   row per channel with each emitting file listed once; it finds the
//!   `sky://storage/changed` call site in the pinned `DispatchMatch.rs` and
//!   `sky://documents/open` in `OpenDocument.rs`; a `//! ## Legacy` module
//!   contributes no rows, a module-level `EVENT` wire contributes one row, an
//!   emit call nested in an expression macro's argument list (`assert_eq!`,
//!   `assert!`) is read with the enclosing local `let` bindings still in
//!   scope, and
//!   a `...::<Module>::Fn` helper reference attributes the helper's wire to the
//!   caller file through `Helpers`/`Resolve`.
//!
//! ## Limits
//!
//! - Reads pinned Common and Mountain sources; it does not run a generator or
//!   write any artefact.
//! - Asserts one representative row per table, not the full table.
//!
//! Because: the Sync mirrors are projections of these derived facts, so a
//! regression in the extractor must fail here before it can change a mirror.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Sync/Handler.rs"]
pub mod Handler;

#[path = "Sync/Helper.rs"]
pub mod Helper;

#[path = "Sync/Sky.rs"]
pub mod Sky;

#[path = "Sync/Tables.rs"]
pub mod Tables;
