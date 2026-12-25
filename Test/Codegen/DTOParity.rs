//! # LibraryMaintain::Test::Codegen::DTOParity: the DTO parity gate
//!
//! ## Contract
//!
//! - `GateWiresDTOParity`: `Gate::Fn` names `DTOParity`.
//! - `ParityPasses`: `Gate::Check::State::DTO_Parity::Fn` accepts the committed
//!   classification, the Mapped targets and the generated outputs.
//! - `ClassificationCounts`: the classification has Mapped 22 / Pending 61 /
//!   Allow 26 = 109 rows, every row has its required owner/missing/reason
//!   fields, and every Mountain serde derive site is covered exactly once.
//! - `MappedTargetsResolve`: every Mapped target resolves to a declared Common
//!   DTO item of the same kind and a valid mode.
//! - `MUST` fail on an uncovered site, an unresolved target or a stale output
//!   (mechanism: `Gate::Check::State::DTO_Parity::Fn`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not mutate the manifests or outputs.
//! - The field-parity rule is the gate's: wire names for `Alias`, Rust field
//!   names for `Adapt`.
//!
//! Because: the classification manifest is the DTO migration ledger, and the
//! gate joins it to the Common DTO source and the generated outputs.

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

#[path = "DTOParity/Parity.rs"]
pub mod Parity;

#[path = "DTOParity/Support.rs"]
pub mod Support;
