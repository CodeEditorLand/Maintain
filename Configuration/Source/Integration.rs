//! # Integration: what an integration decision reads before it merges
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, Apply:bool) -> Type<()>`: prints one block per
//!   repository with branch, upstream, ahead/behind distance and change count,
//!   then a note that nothing was written.
//! - `MUST NOT` merge, push or move a reference; the report is read-only.
//! - Refuses `Apply = true` (mechanism: `Result` returns `Enum::Refused`).
//! - `MUST` walk repositories through `Repository::Read::Walk::Tree` and read changes
//!   through `Repository::Read::State::Status::Fn`.
//!
//! ## Limits
//!
//! - Ahead/behind distance collapses to `(0, 0)` when `graph_ahead_behind`
//!   fails or a revision cannot be resolved.
//! - Does not verify that the printed branch is safe to merge; the decision
//!   stays the owner's.
//!
//! Implementation detail: `Block`, `Head`, `Tracked`, `Distance`, `Target` and
//! `Shown` are private steps of `Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Block;

pub mod Distance;

pub mod Fn;

pub mod Head;

pub mod Shown;

pub mod Target;

pub mod Tracked;
