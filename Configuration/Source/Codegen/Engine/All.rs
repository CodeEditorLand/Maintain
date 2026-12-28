//! # Codegen::Engine::All: every generator over the tree, in one pass
//!
//! ## Contract
//!
//! - `Operations`: the ordered list of `(name, operation)` pairs every
//!   generator pass runs: `Product`, `Identity`, `Sync`, `Contract`, `Tier`,
//!   `SwallowRules`, `DirectoryFence`, `Reverse`, `Services`, `Transport` and
//!   `DTO`.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>>`: run each
//!   operation in order, return the names that changed, and propagate the first
//!   failure naming its operation.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Codegen_Check::Fn` both call this (mechanism: one
//!   `Operations` const).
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

pub mod Operations;
