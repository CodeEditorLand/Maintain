//! # LibraryMaintain::Test::TypeScriptValidation: the tsrs type-check gate
//!
//! ## Contract
//!
//! - `Validate_Gate_Accepts_Valid_And_Refuses_Type_Error`: `Validate::Gate::Fn`
//!   accepts a well-typed script and refuses a type error with the structured
//!   `TS` diagnostic code, label and position.
//! - `Machine_Run_TypeChecks_Rendered_Output`: `Machine::Entry::Run::Fn`
//!   refuses a patch whose rendered initialiser violates its type annotation,
//!   not only one that fails to parse.
//! - `Machine_Module_TypeChecks_Rendered_Module`: `Machine::Entry::Module::Fn`
//!   refuses a typed declaration whose value does not satisfy its annotation.
//! - `Machine_Render_Skips_Type_Check`: `Machine::Entry::Render::Fn` and
//!   `Machine::Entry::Render_Module::Fn` return rendered text without the tsrs
//!   gate, so the shared write stage is the one gate for generator outputs.
//! - `Eliminated_Fn_TypeChecks_Generated_Output`: the codegen output form
//!   `Generator::Codegen::Output::Eliminated::Fn::Fn` refuses a `.ts` type
//!   error before writing and stamps a valid script.
//! - `Table_Validate_TypeChecks_Emitted_Text`:
//!   `Generator::Codegen::Engine::Table::Validate` refuses a type error in
//!   emitted text and accepts valid emitted text.
//! - `Artifact_Verify_Uses_Tsrs_Gate`: the Store `Artifact::Machine` Verify
//!   state fails a TypeScript artifact through the same tsrs gate.
//! - `Directory_Output_Ts_Files_Are_Gated`:
//!   `Gate::Generation::At::TypeScript_Validity_Check_At::Fn` walks a directory
//!   output from the generation ledger and Gates each `.ts`/`.d.ts` file at its
//!   real path; a valid DTO directory passes and an invalid file is refused
//!   with its structured tsrs diagnostic.
//! - `Cache` (`TypeScriptValidation/Cache.rs`): the per-file tsrs outcome cache
//!   matrix - cold/warm/input-change/config-change/forced-recheck and
//!   disabled-cache coverage plus failed-outcome non-recording and stale-pass
//!   eviction through `Gate::Generation::At::TypeScript_Validity_Check_At`.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism: `expect`
//!   / `expect_err`).
//!
//! ## Limits
//!
//! - Most fixtures are in-memory strings; the directory-output test builds a
//!   typed `Registry::Ledger::RegistryLedgerRow` view and writes DTO `.d.ts`
//!   files under the temp directory and removes them.
//! - The valid and invalid fixtures cover a type mismatch (`TS2322`) and an
//!   unknown-name error (`TS2304`); they do not enumerate every diagnostic.
//!
//! Because: generated TypeScript must be type-checked by tsrs at the same gate
//! that writes it, so a type error fails generation instead of reaching a
//! parser-only pass.
//!
//! Test harness: the test functions share the `Checked` fixture.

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

#[path = "TypeScriptValidation/Cases.rs"]
pub mod Cases;

#[path = "TypeScriptValidation/Support.rs"]
pub mod Support;

#[path = "TypeScriptValidation/Cache.rs"]
pub mod Cache;
