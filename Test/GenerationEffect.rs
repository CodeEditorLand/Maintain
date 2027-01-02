//! # LibraryMaintain::Test::GenerationEffect: the generation effect interpreter
//!
//! ## Contract
//!
//! - `Write_Effect_Writes_Through_Eliminate_And_Reports_Change`: applying a
//!   `Write` effect forms the text through
//!   `Eliminate::Stage::Emit::Form::Checked::Fn`, stamps the producer once,
//!   writes only when the bytes differ, and a second apply reports
//!   `Changed:false`.
//! - `Emit_Write_Builds_And_Applies_Write_Effect`:
//!   `Generator::Codegen::Engine::Emit::Write` builds the `Write` effect,
//!   reports the changed answer and honors a dry run.
//! - `Codegen_Generators_Share_One_Write_Stage`: every Codegen generator source
//!   writes and compares through
//!   `Generator::Codegen::Engine::Emit::Write`/`Emit::Apply` or the
//!   `Emit::Skip` pre-render probe that delegates to it; the generator tree
//!   contains no `Table::Differs`, `Table::Write` or `WriteChangedBytes` call
//!   (the shared `CodegenOutput/Source/Output/Batch.rs` Verbatim path is the
//!   one documented `Hosted::File::Writes::WriteChanged` user), and `std::fs::write`
//!   appears only in `CodegenReverse/Source/Reverse/Fn.rs` for the authored
//!   `ReversePolicy.ts` section.
//! - `Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache`: a pre-render
//!   marker skips the renderer for an unchanged artifact, re-renders on a
//!   changed material or tampered output, never records on a dry run, and
//!   supports the two-phase `Begin`/`Ticket` and verbatim `Verbatim` paths.
//! - `Write_Effect_Dry_Run_Compares_Without_Writing`: a dry-run `Write` reports
//!   whether the bytes differ without creating the file.
//! - `Write_Effect_Compares_Bytes_Exactly`: a passthrough extension writes and
//!   compares the exact bytes; a changed byte reports `Changed:true`.
//! - `Write_Effect_TypeScript_Validates_Through_Tsrs_Gate`: a `.ts` write
//!   refuses a tsrs type error on both the real and dry run without writing,
//!   and writes a valid script through the `Eliminate::Emit` gate.
//! - `Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache`: an on-disk
//!   output altered after the emit skip cache recorded its digest is a miss
//!   that restores the formed bytes; a dry run reports changed without writing
//!   and a clean rerun reports unchanged.
//! - `Delete_Effect_Removes_File_And_Dry_Run_Keeps_It`: a dry-run `Delete`
//!   reports whether the file exists and keeps it; a real `Delete` removes it
//!   and a second delete reports `Changed:false`.
//! - `Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not`: a dry-run `Record`
//!   returns the receipt without opening the store; a real `Record` writes one
//!   `Receipt` row; a record without a store is refused.
//! - `Watch_Effect_Records_Intent_Without_Writing`: `Watch` returns the watched
//!   path and never creates a file.
//! - `Artifact_Machine_Commit_Applies_Write_Then_Record`: the generic
//!   `Artifact::Machine` commit effect applies through the same interpreter,
//!   writing once and recording an unchanged receipt on the next run.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism: `expect`
//!   / `expect_err`).
//!
//! ## Limits
//!
//! - Fixtures are scratch files under the process temp directory, removed when
//!   the test ends.
//! - The tests cover the Maintain stage; the Store interpreter's stage trait is
//!   the seam, so a second stage is not exercised here.
//! - The write-stage scan reads generator sources as text; it does not compile
//!   or evaluate them.
//!
//! Because: every generator effect executes through one interpreter, so a dry
//! run, a real run and a receipt are proven on the same path the CLI uses.
//!
//! Test harness: the test functions share the `Scratch`, `Write_At` and `Echo`
//! fixtures.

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

#[path = "GenerationEffect/Cases.rs"]
pub mod Cases;

#[path = "GenerationEffect/Support.rs"]
pub mod Support;
