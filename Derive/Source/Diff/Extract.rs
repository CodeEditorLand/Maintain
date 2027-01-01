//! # Derive::Diff::Extract: read the selectable diff backends
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Vec<Realization::ProjectRealization>,
//!   Vec<String>>`: parses one module, finds the `linesDiffComputers` object
//!   literal and returns each readable member as a realization.
//! - `Receipt(Text, Path) -> Result<Receipt::ProjectReceiptRow, Vec<String>>`:
//!   counts every factory member as `Candidate` and the readable ones as
//!   `Recognized`, with `Unsupported` the gap.
//! - `MUST` count coverage at the member level: a member whose expression form
//!   is unreadable stays in `Candidate` and is omitted from `Records`.
//! - Refuses a missing `linesDiffComputers` declaration by yielding no records,
//!   not an error (mechanism: empty `Vec`).
//! - Refuses to describe behaviour: only the expression form (`Arrow`, `Call`,
//!   `New`, `Other`) is recorded (mechanism: `Form`).
//!
//! ## Limits
//!
//! - Does not evaluate or describe what a backend computes.
//! - Reads only a top-level variable declaration named `linesDiffComputers`,
//!   including an `export` wrapper and `satisfies`, `as` and parenthesized
//!   wrappers.
//! - Counts only plain object-property members; a spread or other property kind
//!   is skipped before `Candidate` is incremented.
//! - A result with no `Records` cannot distinguish an absent declaration from
//!   one with no readable members.
//!
//! Cohesive mechanism: `Found`, `Fn` and `Receipt` are the one selection pass;
//! `Receipt` re-runs the same `Extractor` so records and counts agree, and the
//! private `Extractor`, `Statement`, `Declarations`, `Unwrap`, `Members` and
//! `Form` helpers serve that pass alone.

#[path = "Extract/Contract.rs"]
pub mod Contract;

#[path = "Extract/Derive.rs"]
pub mod Derive;

#[path = "Extract/Read.rs"]
pub mod Read;
