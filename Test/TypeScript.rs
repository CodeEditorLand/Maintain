//! # LibraryMaintain::Test::TypeScript: the TypeScript machine and the generation effect
//!
//! ## Contract
//!
//! - `Replaces_Only_The_Generated_Initialiser`: the TypeScript machine replaces
//!   one declaration initialiser through OXC and leaves the header and every
//!   other declaration byte-identical.
//! - `Refuses_A_Symbol_Collision`: a patch whose name is already an interface
//!   is refused by `Model::Source::Struct::Check`.
//! - `Refuses_A_Schema_Collision`: an array whose object elements disagree on
//!   their key set is refused before rendering.
//! - `Refuses_A_Transition_Out_Of_Order`: `Render` before `Validate` is
//!   refused.
//! - `Table_Render_Parse_Render_Is_Byte_Equal`:
//!   `Generator::Codegen::Engine::Table::Render` renders through the TypeScript machine
//!   and re-rendering the produced text is byte-equal.
//! - `AsConst_Satisfies_Model_Round_Trips`: an `as const satisfies` array
//!   round-trips through OXC, including a `readonly T[]` type tail.
//! - `Default_Export_Is_Patchable`: the `export default` declaration named
//!   `default` is patched at its OXC span.
//! - `AsConst_Satisfies_Declaration_Is_A_Value`: a declaration whose
//!   initialiser is `[] as const satisfies ...` is classified as a value and
//!   can be patched.
//! - `Store_Generation_Machine_Advances_And_Validates_Effect`: the authored
//!   `Generation` rows advance through `Store::Build::Generation::Advance` and
//!   the pure `Effect::Enum` validates a write.
//! - `Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit`: the generic
//!   artifact machine drives a kind through the lifecycle and returns a write
//!   effect.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism: `expect`
//!   / `expect_err`).
//!
//! ## Limits
//!
//! - The collision fixtures are in-memory strings; they do not read the
//!   committed ReversePolicy.ts.
//! - The effect test validates the pure value only; the interpreter is covered
//!   by `Test/GenerationEffect.rs`.
//!
//! Because: the TypeScript state machine and the Store generation rows are the
//! generic layer every TypeScript emitter migrates onto.
//!
//! Test harness: the test functions share the `Row` and `Echo` fixtures.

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

#[path = "TypeScript/Cases.rs"]
pub mod Cases;

#[path = "TypeScript/Support.rs"]
pub mod Support;
