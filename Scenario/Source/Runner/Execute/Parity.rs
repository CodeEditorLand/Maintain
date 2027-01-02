//! # Scenario::Runner::Execute::Parity: package binding and production-parity environment, package, extension, plan and report actions
//!
//! ## Contract
//!
//! - `PackageBinding::Fn`: evaluates the package/extension/launch binding gate
//!   over the inspected package, extension directory and launch evidence.
//! - `ParityEnvironment::Fn`, `ParityPackage::Fn`, `ParityExtension::Fn`,
//!   `ParityPlan::Fn`: inspect the launch environment, package directory and
//!   extension directory and build the planned-run observation.
//! - `ParityReport::Fn`: assembles the plan-only parity report artifact, writes
//!   the optional output JSON and passes only when validation passed and any
//!   required binding passed.
//!
//! ## Limits
//!
//! - Reads and records evidence through `Scenario::ProductionParity`; never
//!   launches a product process.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PackageBinding;

pub mod ParityEnvironment;

pub mod ParityExtension;

pub mod ParityPackage;

pub mod ParityPlan;

pub mod ParityReport;
