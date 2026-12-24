//! # Knowledge::Workaround: declare the workaround rows Maintain authors
//!
//! ## Contract
//!
//! - `Rows::Fn() -> Vec<Type>`: the declared workaround rows Maintain authors.
//! - `Obligations::Fn() -> Vec<Obligation>`: the obligations those causes name.
//! - `Fn::Fn(Store) -> Result<(usize, usize), String>`: write obligations and
//!   rows through `Store::Workflow::Obligation::Write` and
//!   `Store::Workflow::Workaround::Write_With::Fn`, returning the rows-written
//!   and obligations-written counts.
//! - `MUST` report the count it wrote; the write is never silent.
//!
//! ## Limits
//!
//! - Does not validate rows here; `Store::Workflow::Workaround` owns the
//!   refusal of a missing cause, retirement condition or witness, or an
//!   undeclared regime.
//! - Does not render `Model/Workarounds.md`; each Element renders it from the
//!   store.
//!
//! Because: a workaround kept only in code is invisible debt.
//!
//! Schema index: `Workaround` declares its three leaves.

#[path = "Workaround/Fn.rs"]
pub mod Fn;

#[path = "Workaround/Obligations.rs"]
pub mod Obligations;

#[path = "Workaround/Rows.rs"]
pub mod Rows;
