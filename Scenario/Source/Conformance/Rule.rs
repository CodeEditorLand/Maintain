//! # Scenario::Conformance::Rule: per-invariant rule evaluators
//!
//! ## Contract
//!
//! - `Evaluate_Rule::Fn(Observations, Rule) -> (expected, actual, pass, message)`
//!   dispatches every `Invariant::Enum` variant to its rule leaf.
//! - `Workbench`: status-item, statusbar-duplicate and DOM-id rules.
//! - `SCM`: SCM provider, SCM-row/Git multiset and Git index round-trip
//!   rules.
//! - `Edit`: edit-once and format-once rules.
//! - `Notification`: toast, dialog and command once-per-request rules.
//! - `Effect`: effect-once and effect-counter uniqueness rules with the
//!   effect ledger helpers.
//! - `Extension`: language-provider uniqueness, extension-host log
//!   cleanliness and package-binding rules.
//! - `Finalize`: the shared pass/message finalizer.
//!
//! ## Limits
//!
//! - Pure evaluation over the observation map; a missing observation is a
//!   failure and every message names the offending value.

pub mod Edit;

pub mod Effect;

pub mod Evaluate_Rule;

pub mod Extension;

pub mod Finalize;

pub mod Notification;

pub mod SCM;

pub mod Workbench;
