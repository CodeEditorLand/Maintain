//! # Knowledge::Round: the automaton, one tick at a time
//!
//! ## Contract
//!
//! - `Fn::Fn(Store, Facts) -> Result<Outcome::RoundOutcomeRow, String>`: express one
//!   round as a `Step(&State, Pass)` and drive it with `Kernel::Fix::Run::Fn`
//!   (at most `Cap::Const` passes) until the state hash stops moving,
//!   oscillates, or the cap is reached.
//! - `State::Fn(Store) -> Result<String, String>`: digest the sorted Service,
//!   Artefact and Claim rows; a non-file store hashes as `"empty"`.
//! - `MUST` ingest `Facts` only when its digest differs from the recorded clock
//!   input.
//! - `MUST NOT` include the Clock table in the state hash.
//! - `MUST` stop at `Cap::Const` rounds and report `Converged: false`,
//!   `Oscillated: false` (mechanism: `Kernel::Fix::Error::Enum::Unsettled`).
//! - Refuses oscillation as success: a repeated state hash returns `Oscillated:
//!   true` (mechanism: `Kernel::Fix::Error::Enum::Oscillates`).
//! - `Converged` is set only when a round's state equals the previous state
//!   (mechanism: `Kernel::Fix::Run::Fn` fixed point, `Now == Previous`).
//!
//! ## Limits
//!
//! - `Cap::Const` bounds the `Kernel::Fix::Run::Fn` driver at 16 passes; a run
//!   not settled by then is reported unsettled. Equality is `String` equality
//!   on the state hash.
//! - Does not validate that `Facts` exists before reading; read errors are
//!   returned as `String` messages.
//!
//! Because: with a fixed-point loop the build needs no scheduler and cycles
//! become observable.
//!
//! Schema index: `Round` declares its seven leaves.

#[path = "Round/Cap.rs"]
pub mod Cap;

#[path = "Round/Clock.rs"]
pub mod Clock;

#[path = "Round/Fn.rs"]
pub mod Fn;

#[path = "Round/Input.rs"]
pub mod Input;

#[path = "Round/Outcome.rs"]
pub mod Outcome;

#[path = "Round/Recorded.rs"]
pub mod Recorded;

#[path = "Round/State.rs"]
pub mod State;
