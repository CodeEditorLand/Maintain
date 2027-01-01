//! # Update: the dependency update pass and the values it decides
//!
//! ## Contract
//!
//! - `MUST` build a plan without writing: building one reads manifests, the
//!   lock file and the policy only (mechanism:
//!   `Update::Planning::Plan::Run::Build::Fn`).
//! - `MUST` route every program a plan names through `Runtime::Command`, never
//!   a spawn site of this module (mechanism: `Apply` and `Require` call
//!   `Runtime::Command::Run::Fn`).
//! - `MUST` record every entry a run saw and left alone as a
//!   `Update::Planning::Plan::Model::Refusal::ModelRefusal` carrying its reason
//!   (mechanism: `Refusals` field of
//!   `Update::Planning::Plan::PlanningPlanRow`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Plan`, `Apply`, `Refuse`,
//!   `Require`, `Ecosystem` and the remaining children own the plan, apply,
//!   refusal rule, inventory, filter and reporting.
//!
//! Schema index: `Update` declares the update context of the crate.

pub mod Contract;

pub mod Execution;

pub mod Inventory;

pub mod Planning;
