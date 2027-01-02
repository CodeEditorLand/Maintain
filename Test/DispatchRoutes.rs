//! # LibraryMaintain::Test::DispatchRoutes: dispatch arms read structurally
//!
//! ## Contract
//!
//! - `Extract`: parses `DispatchMatch.rs` with `syn`, descends the token groups
//!   of every `Compositional::Trigger!` and `Compositional::Lookup!` invocation
//!   (the same macro-token descent as `DeriveSkyChannel::SkyChannel::Extract`),
//!   and records every
//!   `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const` path
//!   reference plus every string literal match-arm pattern in source order.
//! - `MUST` read the `Rows` literal arms of a `Compositional::Trigger!` table
//!   (for example `cocoon:notify`) even though they are not `syn::ExprMatch`
//!   nodes in the file's own syntax tree.
//! - `MUST` resolve every referenced `Store::Foundation::Vocabulary::IPC`
//!   constant through the `Substrate/Store/Source/Foundation/Vocabulary` module
//!   tree to a wire string, and every wire MUST appear in
//!   `Common::IPC::Channel`'s `DefineChannels!` table or in a
//!   `HandlerRegistry.rs` row (mechanism: syn parse of both tables and the
//!   typed `Extract::Entry::Handlers` reader; no text/regex scan of the
//!   dispatch arms).
//! - `MUST` report coverage: wires in the dispatch arms missing from
//!   `HandlerRegistry.rs`, and registry wires absent from the dispatch arms.
//! - `MUST` see at least 100 distinct constants and 200 registry rows (guards
//!   against a vacuous pass).
//!
//! ## Limits
//!
//! - Only `Compositional::Trigger!`/`Lookup!` macro token groups are read;
//!   dispatch arms outside those macros are invisible.
//! - Prefix guards (`command.starts_with("terminal:")`) are not extracted as
//!   wires; only exact string-literal patterns are.
//! - Constants are resolved by module path through the `IPC` module tree of
//!   `Foundation/Vocabulary/`; an alias or computed wire is reported
//!   unresolved, never guessed.
//! - Reads the pinned Mountain, Common and Store siblings; a standalone
//!   checkout reports `NotEvaluated`, never agreement.
//!
//! Because: the route table is hand-authored Rust that the build derives facts
//! from; parsing it structurally proves every referenced vocabulary constant
//! names a real wire and measures its overlap with the generated handler
//! registry.
//!
//! Test harness: the test functions share the `Extracted` and `Collector`
//! visitors and the `Vocabulary` reader; channel wires come from the canonical
//! IPC descriptor table.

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

#[path = "DispatchRoutes/Cases.rs"]
pub mod Cases;

#[path = "DispatchRoutes/Support.rs"]
pub mod Support;
