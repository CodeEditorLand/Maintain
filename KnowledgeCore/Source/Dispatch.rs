//! # Knowledge::Dispatch: run the producers the round says are needed
//!
//! ## Contract
//!
//! - `Fn::Fn(Store, Cap) -> Result<Outcome::DispatchOutcomeRow, String>`: reads
//!   every claim, evaluates readiness through `Store::Runtime::Poll::Fn`,
//!   groups waiting claims by producer, runs each declared producer command
//!   from the Land root, and repeats until no producer is needed or `Rounds >
//!   Cap`.
//! - `Outcome::DispatchOutcomeRow` records evaluation rounds, producers run,
//!   still-waiting claims, and the round row from
//!   `Store::Flow::Round::Advance::Fn`.
//! - `MUST` run only producers in `Producers::Const` and refuse an undeclared
//!   producer by name (mechanism: `Result`).
//! - Refuses an absent store (mechanism: `Result`), a failed producer start or
//!   non-zero exit (mechanism: `Result`), and an unresolved Land root
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not retry a producer after a failed command; the first failure
//!   returns.
//! - Does not verify published artefacts beyond `Store::Runtime::Poll`
//!   readiness.
//! - A producer command runs through `sh -c` (the resolved POSIX shell, with
//!   its directory on the child `PATH`); shell interpretation is part of the
//!   declared command.
//!
//! Cohesive mechanism: `Outcome::DispatchOutcomeRow` is the result of `Fn::Fn`;
//! `Producers::Const` and `Command_For::Fn` are its declaration table and
//! lookup.
//!
//! Schema index: `Dispatch` declares its four leaves.

#[path = "Dispatch/Command_For.rs"]
pub mod Command_For;

#[path = "Dispatch/Fn.rs"]
pub mod Fn;

#[path = "Dispatch/Outcome.rs"]
pub mod Outcome;

#[path = "Dispatch/Producers.rs"]
pub mod Producers;
