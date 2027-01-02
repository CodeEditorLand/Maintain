//! # Scenario::Conformance::Outcome: outcome evaluation and summary entry points
//!
//! ## Contract
//!
//! - `Evaluate::Fn(Observations, Invariants) -> Vec<Evidence>`: evaluate every
//!   invariant into one evidence row each through `Rule::Evaluate_Rule::Fn`.
//! - `Evaluate_Outcome::Fn(Observations, Invariants, Scenario_ID, Step_ID) ->
//!   Assertion::Outcome`: wrap the evidence in one `land.verification.outcome/1`
//!   document with scenario/step ids, generated timestamp, summary and verdict.
//! - `Summary_Text::Fn(Outcome) -> String`: one-line pass summary plus every
//!   failed invariant message.
//!
//! ## Limits
//!
//! - Pure evaluation over observations; the outcome schema stays with
//!   `Scenario::Assertion` and the report writer with `Scenario::Report`.

pub mod Evaluate;

pub mod Evaluate_Outcome;

pub mod Summary_Text;
