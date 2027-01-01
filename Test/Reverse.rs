//! # LibraryMaintain::Test::Reverse: the reverse registry derives from facts and senders
//!
//! ## Contract
//!
//! - `Route_Facts_Derive`: calls `DeriveReverse::Reverse::Fn` on the repository
//!   root and asserts the derived table is non-empty with unique `(Key, Kind)`
//!   rows in `Key` then `Kind` order and every `Key`, `Shape`, `Proxy`,
//!   `Family`, `HandlerID` (`Reverse.ts#<Key>`), `Mode` and `Source` family
//!   populated.
//! - `Route_Facts_Are_Not_Parsed_From_Policy`: the policy parser ignores the
//!   generated `RouteFacts` section (a copy with an empty array still parses
//!   the authored policy), and two derivations return identical rows.
//! - `Policy_Section_Matches_Derived_Rows`:
//!   `CodegenReverse::Reverse::RenderPolicy::Fn` reproduces the committed
//!   `RouteFacts` section byte for byte from the derived rows, so the generated
//!   policy section and `ReverseRoutes.ts` are one projection.
//! - `Compact_Projections_Match_Derived_Rows`: `RenderProtocol::Fn` and
//!   `RenderAdapters::Fn` reproduce the committed
//!   `ReverseProtocol.ts`/`ReverseAdapters.ts` bytes from the derived rows and
//!   projection, emit shared string pools plus positional numeric rows/decoders
//!   (no per-row object literals), and preserve the proxy/shape/adapter row
//!   counts; the interface-minus-`Shape` aliases resolve the `invokeTool`
//!   parameters/codecs for both `ExtHostChatSkills` and
//!   `ExtHostLanguageModelTools`.
//! - `MUST` fail loudly when the policy, Rest facts or Mountain source cannot
//!   be read; no silent skip.
//!
//! ## Limits
//!
//! - Reads source and generated facts at test time; does not execute a route
//!   handler or run the TypeScript parity test (that stays in
//!   `Element/Cocoon/Test/Protocol/ReverseRoutes.test.ts`).
//! - The policy-without-RouteFacts probe mutates an in-memory copy only; the
//!   committed policy is never modified.
//!
//! Because: the parity test proves the derived metadata equals the live hand
//! tables, and this test proves the derivation no longer reads its own output.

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

#[path = "Reverse/Cases.rs"]
pub mod Cases;

#[path = "Reverse/Config.rs"]
pub mod Config;

#[path = "Reverse/Support.rs"]
pub mod Support;
