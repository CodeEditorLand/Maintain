//! # VerificationMatrix: typed invariant -> gate -> test -> probe -> evidence -> negative control
//!
//! ## Contract
//!
//! - `Model`: the typed verification matrix schema
//!   (`Land.VerificationMatrix/1`): one row per ownership invariant, contract
//!   invariant or bug-class rule with its structural gates, unit/vitest tests,
//!   packaged probes/scenarios, evidence artifacts and negative controls.
//! - `Registry`: the one authored matrix table. Every registered validator is
//!   mapped, every packaged conformance scenario is a probe, and every probe
//!   names at least one negative control.
//! - `Evaluate`: the pure projection of the authored rows into the matrix,
//!   coverage counts and findings. It fails an invariant with no check
//!   (`InvariantWithoutCheck`) and a probe without a negative control
//!   (`ProbeWithoutNegativeControl`).
//! - `Gate`: `Check(<LandRoot>) -> Result<(), String>` runs the pure evaluation
//!   and validates every referenced gate, test anchor, scenario, probe token,
//!   evidence artifact and negative control against the tree. It also fails
//!   when a registered validator or packaged conformance scenario is absent
//!   from the matrix, and when a validator, derivation gate or named gate has
//!   no explicit input declaration (or an owner/digest input does not resolve).
//! - `Render`: deterministic Markdown and JSON projections of the matrix for
//!   reports and evidence review.
//! - `Gaps`: typed missing-check findings for known bug-class rules whose
//!   validator module exists but is not registered (or whose validator does not
//!   exist yet). Gaps are reported by the validator as `Info` rows and do not
//!   turn the gate red until they become matrix invariants.
//!
//! `Model`, `Registry`, `Evaluate` and `Render` live in the lower
//! `VerificationMatrix` leaf crate (`::VerificationMatrix::{Model, Registry,
//! Evaluate, Render}`); this module keeps the tree-checking `Gate` and `Tests`.
//!
//! ## Limits
//!
//! - Static and read-only: the gate never builds, launches or runs a packaged
//!   probe. Packaged probe evidence paths are templates written by `Maintain
//!   Test --Scenario <id> --Output <report.json>` after the build hold is
//!   lifted.
//! - Test anchors are checked lexically (file exists and contains the function
//!   or vitest title); the matrix does not execute tests.
//! - Rows reference the existing owners (`Validate::Registry`, `Gate::Fn`,
//!   `Scenario::Builtin`, `Scenario::Assertion`, `Scenario::Conformance`,
//!   `Ownership`) and duplicate none of them.

pub mod Gate;

#[cfg(test)]
mod Tests;
