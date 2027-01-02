//! # Scenario::Runner::Step::Assertion: evaluate and write typed step assertions
//!
//! ## Contract
//!
//! - `Argument::Fn`: parses the optional `assertions` JSON argument of one
//!   step.
//! - `Write_Outcome::Fn`: writes one outcome document as pretty JSON with a
//!   trailing newline.
//! - `Evaluate::Fn`: evaluates the typed rules, records the outcome and writes
//!   it when the step names an `output` path; `Base_Matched` carries the legacy
//!   `expect` verdict so a typed assertion can never turn a failed legacy
//!   expectation into a pass.
//! - `Apply::Fn`: applies the optional typed assertions to one observation
//!   after the legacy expectation already decided `Base_Matched`.
//! - `Is_Ready::Fn`: whether a JSON value is truthy for observer readiness
//!   polling.
//!
//! ## Limits
//!
//! - Evaluates and records outcomes only; the action leaves own the
//!   observations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Apply;

pub mod Argument;

pub mod Evaluate;

pub mod Is_Ready;

pub mod Write_Outcome;
