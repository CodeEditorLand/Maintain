//! # LibraryMaintain::Test::RelayTable: Cocoon Relay's generated MainThread protocol table resolves
//!
//! ## Contract
//!
//! - `Method_Table_Resolves`: reads generated
//!   `Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`'s
//!   `MainThreadMethodTable` (570 entries: 565 upstream + 5 explicit legacy
//!   rows) and validates every key against the same file's generated
//!   `MainThreadMethodRows` inventory (86 shapes with methods / 565 methods)
//!   and every value against Common's `DefineChannels!` wires, the canonical
//!   `Store::Upstream::EffectClaim` rows and Mountain's explicit `Routes.rs`
//!   static `Const`.
//! - `MUST` assert all 570 entries and 5 legacy rows are read, 565 upstream
//!   keys resolve against `MainThreadMethodRows`, every unresolved key is one
//!   of the generated legacy rows the inventory does not declare yet
//!   (`$showInputBox`, `$show`, `$resize`, `$showTextDocument`, `$saveAs`), and
//!   every value resolves against the strict vocabulary; the two Diagnostics
//!   wires are exact `EffectClaims` rows and `Config::KnownDangling` is empty;
//!   the unresolved and dangling lists are printed, never hidden.
//! - The five unresolved keys are verified legacy/upstream-only spellings: the
//!   Rest protocol facts (`Store::Contract::Proxy`/`Store::Contract::Schema`
//!   rows in `Target/Knowledge.redb`, extracted from `extHost.protocol.ts`) do
//!   not declare `MainThreadOutputServiceShape.$show`,
//!   `MainThreadQuickOpenShape.$showInputBox`,
//!   `MainThreadTerminalServiceShape.$resize`,
//!   `MainThreadTextEditorsShape.$showTextDocument` or
//!   `MainThreadWorkspaceShape.$saveAs`, and the compiled Rest ext-host
//!   protocol has no such methods, so they cannot resolve against the generated
//!   `MainThreadMethodRows` inventory; their wire values still resolve against
//!   Mountain's route/claim vocabulary, so the table keeps them as forward
//!   mappings instead of deleting them.
//! - `MUST` assert `Resolved + Unresolved == 570`, `Resolved == 565`,
//!   `Unresolved == 5`, `Evidence + Dangling == 570`, and the generated table
//!   is non-vacuous (86 shapes with methods, 565 methods).
//! - `Fallback_Matches_RelayMethod`: for every table entry, `Fallback` returns
//!   the mapped wire with and without the `ExtHostRPC/` prefix; the `$scm:`,
//!   `<Shape>.<name>` and stripped fallbacks match the cases
//!   `Cocoon/Test/Relay.test.ts` asserts.
//! - `Unknown_Key_Is_Reported`: a synthetic entry absent from
//!   `MainThreadMethodRows` is reported in `Unresolved`, not resolved.
//! - `MUST` fail when MainThreadProtocol.ts, Channel.rs, the
//!   `Store::Upstream::EffectClaim` rows, Dispatcher/Routes.rs or the Relay
//!   source cannot be read or parsed; no silent skip.
//!
//! ## Limits
//!
//! - Reads source at test time; does not execute `RelayMethod` or
//!   `RelayParameters`.
//! - Does not read Rest's `Target/Protocol.json`; the generated
//!   `MainThreadProtocol.ts` is the only protocol fact read.
//! - Does not validate `MainThreadMethodTable` keys against Rest facts beyond
//!   the generated table at test time, so the five explicit legacy keys are
//!   still reported rather than proven absent here; they were checked
//!   statically against the Rest protocol facts (`Store::Contract::Proxy`/
//!   `Store::Contract::Schema` rows in `Target/Knowledge.redb`) and the
//!   compiled ext-host protocol when the table was audited.
//! - `Vocabulary::Resolve` handles `Exact`, `Prefix` and `Suffix` claims; the
//!   Diagnostics wires are exact rows in the generated claims table and are
//!   proven like every other exact claim.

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
