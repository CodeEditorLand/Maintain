//! # Mine::Outcome: eval, ledger-path, promote and split leaves
//!
//! ## Contract
//!
//! - Declares the `Outcome` children of `Mine`: `Eval`, `LedgerPath`,
//!   `Promote` and `Split`; each is read from `Mine/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Eval.rs"]
pub mod Eval;

#[path = "LedgerPath.rs"]
pub mod LedgerPath;

#[path = "Promote.rs"]
pub mod Promote;

#[path = "Split.rs"]
pub mod Split;
