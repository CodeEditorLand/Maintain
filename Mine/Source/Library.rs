//! # Mine: one miner round over the assembly port
//!
//! ## Contract
//!
//! - Declares the leaves: `Rank`, `TestSample`, `Unclaimed`, `Propose`,
//!   `IgnoreRow`, `Triage`, `Ignore`, `Split`, `Eval`, `Promote`, `Round` and
//!   `LedgerPath` (`Fn`).
//! - `Round::Fn(<Store>, <Ledger>, <DryRun>) -> Result<String, String>`: walk
//!   the `Procedure/Assembly` hooks (`begin -> derive -> gate -> measure ->
//!   apply -> settle -> retire`), run one step per hook, and return the printed
//!   summary.
//! - `MUST NOT` write under `DryRun` (mechanism: the guards in `Round::Fn`).
//! - `MUST` refuse a gate with error diagnostics before proposing (mechanism:
//!   the `Refused` flag in `Round::Fn`).
//! - Refuses a missing port transition naming state and hook (mechanism:
//!   `Let_Some` match in `Round::Fn`).
//! - Refuses a candidate that is absent, not `FactKind` or not `Admitted` in
//!   `Promote::Fn` (mechanism: `Result`).
//! - Declares three category routers and re-exports each so `Mine::<Child>`
//!   keeps naming every leaf directly:
//!   - `Cycle`: `Propose`, `Rank`, `Round`, `TestSample` and `Unclaimed`.
//!   - `Filter`: `Ignore`, `IgnoreRow` and `Triage`.
//!   - `Outcome`: `Eval`, `LedgerPath`, `Promote` and `Split`.
//!
//! ## Limits
//!
//! - Does not hardcode a ledger path; the caller passes `Ledger` or `None`.
//! - `Split::Fn` ignores a failure to create `Dir` and refuses only `Units ==
//!   0`.
//! - Does not skip the remaining hooks after a gate refusal; it prevents
//!   `apply` and `settle` writes and the round returns `Err`.
//!
//! Because: the tools existed but nothing drove them as one lifecycle.
//!
//! Schema index: `Mine` declares its child modules.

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

#[macro_use]
pub mod Lexeme;

pub mod Cycle;

pub mod Filter;

pub mod Outcome;

pub use Cycle::*;
pub use Filter::*;
pub use Outcome::*;
