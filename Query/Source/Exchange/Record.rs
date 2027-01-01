//! # Query::Exchange::Record: the immutable content-addressed records
//!
//! ## Contract
//!
//! - `Derivation`/`Seal`/`Serial`/`File`: the derivation name, the content
//!   address, the staging counter and the record path.
//! - `ReadRecord::Fn` and `Commit::Fn`: read back a record after validating it,
//!   and commit one immutable record under its content address.
//! - `Reconciled::RecordReconciled` and `Reconcile::Fn`: the reconciled observation and
//!   its construction from a receipt, observation and offer.
//!
//! ## Limits
//!
//! - Does not make multi-scope publication one transaction; an orphan record
//!   after a failure is harmless.
//!
//! Schema index: `Record` declares its seven leaves.

pub mod Commit;

pub mod File;

pub mod ReadRecord;

pub mod Reconcile;

pub mod Reconciled;

pub mod Seal;

pub mod Serial;
