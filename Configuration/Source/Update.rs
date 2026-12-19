//! # Update: the dependency update pass and the values it decides
//!
//! ## Contract
//!
//! - `MUST` build a plan without writing: building one reads manifests, the
//!   lock file and the policy only (mechanism: `Plan::Build::Fn`).
//! - `MUST` route every program a plan names through `Runtime::Command`, never
//!   a spawn site of this module (mechanism: `Apply` and `Require` call
//!   `Runtime::Command::Run::Fn`).
//! - `MUST` record every entry a run saw and left alone as a
//!   `Plan::Refusal::Struct` carrying its reason (mechanism: `Refusals` field
//!   of `Plan::Struct`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Plan`, `Apply`, `Refuse`,
//!   `Require`, `Ecosystem` and the remaining children own the plan, apply,
//!   refusal rule, inventory, filter and reporting.
//!
//! Schema index: `Update` declares the update context of the crate.

pub mod Apply;

pub mod Ecosystem;

pub mod Plan;

pub mod Refuse;

pub mod Require;

pub mod Run;

pub mod Show;

pub mod Tool;

pub mod Verb;

pub mod Verify;

pub mod Workspace;
