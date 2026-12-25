//! # Build::Driver::Procedure: the hook fold and settle pipeline every Build procedure shares
//!
//! ## Contract
//!
//! - `Outcome`: what one hook produced: `Digest`, `Command`, `Gate` and
//!   `Receipt`.
//! - `Handler<Context>`: `fn(&Context) -> Result<Outcome, String>`.
//! - `Run(&[Store::Workflow::Step::Type], &Context, Handler_For, Name) ->
//!   (Vec<Store::Workflow::Step::Type>, Result<(), String>)`: folds the plan
//!   through `Store::Workflow::Procedure::Advance::Fn` in order, marking `Ran`
//!   on `Ok` and `Refused` plus a stop on `Err`; an unknown hook is refused as
//!   `unknown <Name> hook: <Hook>`.
//! - `Finish(&Path, &[Store::Workflow::Step::Type], Result<(), String>, bool,
//!   &Settle)`: persists the folded steps and refreshes derived tables when the
//!   store is present, settles a fully ran plan under
//!   `<Receipt_Prefix>-<digest12>`, writes the receipt, appends the reduction
//!   and refreshes keys, returning the receipt id.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - `MUST` write no step row, receipt or reduction when the store is absent.
//!
//! ## Limits
//!
//! - Does not own the plan, transitions or receipts;
//!   `Store::Workflow::Procedure` owns them.
//! - Does not own the hook table: each procedure keeps its own `Handler_For`.
//!
//! Because: the export, infer and substitute runners repeated the same fold
//! and settle body; one owner keeps their refusal format and store writes from
//! drifting apart.

pub mod Outcome;

pub mod Handler;

pub mod Verify;

pub mod Settle_Outcome;

pub mod Settle;

pub mod Run;

pub mod Finish;
