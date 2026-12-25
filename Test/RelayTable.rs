//! # LibraryMaintain::Test::RelayTable: Cocoon Relay's hand-authored table resolves
//!
//! ## Contract
//!
//! - `Method_Table_Resolves`: reads
//!   `Cocoon/Source/Protocol/Relay/Value/MethodTable.ts`'s `MethodTable` (67
//!   entries) and validates every key against
//!   `Cocoon/Configuration/Generated/MainContext.ts` (89 shapes / 565 methods)
//!   and every value against Common's `DefineChannels!` wires, Mountain's
//!   generated `EffectClaims::Rows` and Mountain's explicit `Routes` static.
//! - `MUST` assert all 67 entries are read, every value resolves (`Dangling`
//!   empty), and every unresolved key is one of the hand-authored keys the
//!   generated MainContext does not declare yet (`$showInputBox`, `$show`,
//!   `$resize`, `$showTextDocument`, `$saveAs`); the unresolved list is
//!   printed, never hidden.
//! - The five unresolved keys are verified legacy/upstream-only spellings:
//!   Rest's `proxies.json`/`schemas.json` (`extHost.protocol.ts`) do not
//!   declare `MainThreadOutputServiceShape.$show`,
//!   `MainThreadQuickOpenShape.$showInputBox`,
//!   `MainThreadTerminalServiceShape.$resize`,
//!   `MainThreadTextEditorsShape.$showTextDocument` or
//!   `MainThreadWorkspaceShape.$saveAs`, and the compiled Rest ext-host
//!   protocol has no such methods, so they cannot resolve against the generated
//!   `MainContext`; their wire values still resolve against Mountain's
//!   route/claim vocabulary, so the table keeps them as forward mappings
//!   instead of deleting them.
//! - `MUST` assert `Resolved + Unresolved == 67`, at least 62 keys resolve, and
//!   the generated table is non-vacuous (89 shapes, 565 methods).
//! - `Fallback_Matches_RelayMethod`: for every table entry, `Fallback` returns
//!   the mapped wire with and without the `ExtHostRPC/` prefix; the `$scm:`,
//!   `<Shape>.<name>` and stripped fallbacks match the cases
//!   `Cocoon/Test/Relay.test.ts` asserts.
//! - `Unknown_Key_Is_Reported`: a synthetic entry absent from `MainContext` is
//!   reported in `Unresolved`, not resolved.
//! - `MUST` fail when Relay.ts, MainContext.ts, Channel.rs, EffectClaims.rs or
//!   Dispatcher.rs cannot be read or parsed; no silent skip.
//!
//! ## Limits
//!
//! - Reads source at test time; does not execute `RelayMethod` or
//!   `RelayParameters`.
//! - Does not read Rest's `Target/Protocol.json` or Water's `Target`; the
//!   generated `MainContext.ts` is the only protocol fact read.
//! - Does not validate `MethodTable` keys against Rest facts beyond the
//!   generated table at test time, so the five hand-authored keys are still
//!   reported rather than proven absent here; they were checked statically
//!   against Rest's `proxies.json`/`schemas.json` and the compiled ext-host
//!   protocol when the table was audited.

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

#[path = "RelayTable/Cases.rs"]
pub mod Cases;

#[path = "RelayTable/Config.rs"]
pub mod Config;

#[path = "RelayTable/Support.rs"]
pub mod Support;
