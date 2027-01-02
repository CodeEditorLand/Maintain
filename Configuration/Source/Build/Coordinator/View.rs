//! # Build::Coordinator::View: session bounds, counters and immutable published views
//!
//! ## Contract
//!
//! - `Options::Struct` with its `Default` and `Normalized` leaves: bounds,
//!   deadline and ledger capacity of one coordinator session.
//! - `Counters::Struct`: lifecycle counters of one session, read into an
//!   immutable `Snapshot::Struct`.
//! - `Run_View::Struct`: one run as seen through `Handle::Struct::Snapshot` and
//!   `Handle::Struct::Subscribe`.
//! - `Stage_View::Struct`: one stage as seen through the same views.
//! - `Snapshot::Struct`: immutable point-in-time view published through
//!   `Latest`; `Handle::Struct::Snapshot` returns the newest one.
//!
//! ## Limits
//!
//! - `Options::Normalized` is called once by `Entry::Start_With_Clock::Fn`; the
//!   published view is rebuilt after every state transition and never mutated in
//!   place.

pub mod Counters;

pub mod Options;

pub mod Run_View;

pub mod Snapshot;

pub mod Stage_View;
