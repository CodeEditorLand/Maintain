//! # LibraryMaintain::Test::Gate: gate negative controls and profile invariants
//!
//! ## Contract
//!
//! - `Require_Fact(<missing>)`: refuses an absent effectClaims fact instead of
//!   reusing the committed generated file.
//! - `EffectClaimsGateCreatesTemporaryStore`: the effect-claims gate creates
//!   its temporary store directory before writing and cleans it up afterwards.
//! - `Profile_Invariants`: mutated descriptors prove each pure profile
//!   invariant predicate rejects a contradictory Reactor, feature, route-gate,
//!   host or Electron mapping with a named reason.
//! - `Generation`: synthetic ledger views prove the generation registry,
//!   collision, splice and provenance checks refuse duplicate, missing,
//!   retired, stale, colliding, unallowlisted and unbannered rows.
//!
//! ## Limits
//!
//! - The aggregate `Gate::Fn` run belongs to `Gate::Derivation`'s
//!   `ValidationHarnessCheck`; the wiring of every named gate outcome is pinned
//!   by `Build::Driver::Integrality::Fn`.
//! - Synthetic views mutate one field at a time; they do not regenerate
//!   artifacts or run the live tree gates.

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

#[path = "Gate/Gate.rs"]
pub mod Gate;

#[path = "Gate/Generation.rs"]
pub mod Generation;
