//! # Codegen::Engine::All: every generator over the tree, in one pass
//!
//! ## Contract
//!
//! - `Registry::Codegen::Table::VerbTable::Operations::Const`: the ordered list of `(name, operation)` pairs every
//!   generator pass runs: `Product`, `Identity`, `Sync`, `Contract`, `Tier`,
//!   `DirectoryFence`, `Reverse`, `Services`, `Transport` and `DTO`.
//! - `Plan::Waves`/`Plan::Run`: derive dependency-safe waves of independent
//!   operations from the registry declarations and run each wave through the
//!   bounded ordered pool.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>>`: run the
//!   dependency-safe waves, return the names that changed in
//!   `Registry::Codegen::Table::VerbTable::Operations::Const` order, and propagate the first failure naming its
//!   operation.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Internal::Codegen_Check::Fn` both call this (mechanism: one
//!   `Registry::Codegen::Table::VerbTable::Operations::Const`).
//! - `MUST NOT` include `Reconcile`: it compares a Plan with an Export and
//!   generates nothing (mechanism: the const omits it).
//!
//! ## Limits
//!
//! - Does not decide when to run: the build calls it before a real build, the
//!   gate calls it with `DryRun` to compare (mechanism: the flag is the
//!   caller's).
//! - Does not report artefact paths; each generator prints its own `Show`
//!   lines.
//!
//! Because: the build derives every mirror and the gate checks the same set,
//! so the two can never drift into different generator lists.
//!
//! Schema index: `All` declares its children and owns no definition of its
//! own.

pub mod Fn;

pub mod Plan;
