//! # Codegen::Engine::All::Operations: every generator pass, in order
//!
//! ## Contract
//!
//! - `Const`: the ordered list of `(name, operation)` pairs every generator
//!   pass runs, derived by sorting the one authored
//!   `Registry::Codegen::Table::VerbTable` rows by their `Operation_Order`
//!   (rows with `Operation_Order: None` are classified non-operations such as
//!   `Reconcile` and `Profiles`). `Plan::Waves` partitions this order into
//!   dependency-safe waves; the list order stays the deterministic changed-name
//!   order and the conflict tie-break. There is no second hand list:
//!   `Registry::Codegen::Verbs::Fn()`, `Codegen::Engine::Verb::Enum` and this
//!   table all derive from the same declaration, so drift checks and pins are
//!   unnecessary.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Codegen_Check::Fn` both call this (mechanism: one
//!   `Const`).
//! - `MUST NOT` include `Reconcile`: it compares a Plan with an Export and
//!   generates nothing (mechanism: its row has `Operation_Order: None`).
//!
//! ## Limits
//!
//! - The table is lazily materialised once (`LazyLock<Vec<_>>`) from the single
//!   authored declaration; consumers iterate it through `Deref`.

/// Every generator pass, in the order the build runs them.
pub use crate::Registry::Codegen::Table::VerbTable::Operations::Const;
