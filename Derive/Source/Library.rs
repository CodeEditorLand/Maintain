//! # Derive: the self-contained source-derivation leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the base projection contexts that remain in this crate: `Command`,
//!   `Define`, `Diff`, `IPC`, `Registration`, `Relay` and `Table`. The isolated
//!   clusters live in the lower `Derive*` leaf crates (`DeriveEditor`,
//!   `DeriveChannel`, `DeriveDTO`, `DeriveReverse`, `DeriveTransport`,
//!   `DeriveImplementation`, `DeriveRun`, `DeriveFactKeys`, `DeriveDiscard`,
//!   `DeriveRuntime`, `DeriveTrack`).
//! - `MUST` keep every context reachable from `Maintain` through the external
//!   crate path (`crate::<Context>`); the `Implementation` leaf crate owns the
//!   ledger derivation and Maintain owns the registry/CLI/build wiring.
//! - `MUST NOT` depend on `Maintain`; this crate sits below Maintain so a
//!   change to a Maintain generator, validator or driver never recompiles the
//!   derivation cluster, and a change to one context recompiles only this crate
//!   and its dependents.
//! - `Lexeme` registers the local `M!` lexeme name against the shared Factory
//!   lexicon; it owns no shape.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each context owns its own contract.
//! - Does not own dispatch, registry rows, CLI verbs, gates or write policy;
//!   `Maintain` keeps those owners.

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

pub mod Command;

pub mod Diff;

pub mod Define;

pub mod IPC;

pub mod Registration;

pub mod Relay;

pub mod Table;

