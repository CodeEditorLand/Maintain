//! # Build::Coordinator::Outcome: typed results, errors and bounded ledger rows
//!
//! ## Contract
//!
//! - `Report::Struct`: typed result of one completed run: the coordinator
//!   lifecycle reporting contract (`Plan_Key`, `Outcome`, per-stage
//!   `Stage_View`s, `Duration_Ms`).
//! - `Record::Struct`: one bounded outcome-ledger row carrying the run,
//!   generation, plan key, scope, stage/index/name, operation key, outcome kind,
//!   detail and duration.
//! - `Error::Struct`: why a run request did not complete successfully, with
//!   `Error::Closed`, `Error::Dropped` and `Error::ImplDisplay` leaves.
//!
//! ## Limits
//!
//! - Rows hold outcome summaries and messages only, never stage output bodies; the
//!   per-stage detail is the runner's `Ok(String)` or the error message.

pub mod Error;

pub mod Record;

pub mod Report;
