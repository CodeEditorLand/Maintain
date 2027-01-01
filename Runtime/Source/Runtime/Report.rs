//! # Runtime::Report: the record vocabulary and the tab join
//!
//! ## Contract
//!
//! - `Phase::Fn(<DryRun>, <Would>, <Did>) -> &'static str`: returns `<Would>`
//!   when `<DryRun>` is true, `<Did>` otherwise.
//! - `Capture::Fn(<Record>, <Field>)`: appends one record to the development
//!   telemetry ring through `Pulse::Capture::Fn::Fn`.
//! - `Drained::Fn() -> Vec<Entry>`: takes every captured record, oldest first,
//!   through `Pulse::Capture::Drain::Fn`.
//! - `Line::Fn(<Record>, <Field>)`: captures the record and prints
//!   `Evidential::Record::Text::Fn` on stdout.
//! - `Detail::Fn(<Record>, <Field>)`: captures the record and prints
//!   `Evidential::Record::Nested::Fn`, indented, on stdout.
//! - `Warn::Fn(<Subject>, <Record>, <Detail>)`: captures `<Subject>` and
//!   `<Detail>` and prints `Evidential::Record::Refused::Fn` on stderr.
//! - `MUST` render every record through the shared `Evidential` grammar, so
//!   Maintain and the other Elements spell a record the same way.
//!
//! ## Limits
//!
//! - Does not own the grammar: `Word`, `Text`, `Nested` and `Refused` live in
//!   `Substrate/Evidential`, and `Evidential::Field::Clean::Fn` folds tabs and
//!   newlines.
//! - Does not guarantee the ring keeps a record: the ring is bounded and drops
//!   the oldest entry on overflow.
//!
//! Because: one vocabulary below the Elements keeps a new record one variant
//! and every producer's spelling identical.
//!
//! Cohesive mechanism: `Line::Fn`, `Detail::Fn` and `Warn::Fn` capture through
//! `Capture::Fn`; splitting them would let a print skip the telemetry ring.
//!
//! Schema index: `Report` declares the record vocabulary leaves and `Phase`.

#[path = "Report/Capture.rs"]
pub mod Capture;

#[path = "Report/Detail.rs"]
pub mod Detail;

#[path = "Report/Drained.rs"]
pub mod Drained;

#[path = "Report/Line.rs"]
pub mod Line;

#[path = "Report/Phase.rs"]
pub mod Phase;

#[path = "Report/Warn.rs"]
pub mod Warn;

pub use Detail::Fn as Detail;

pub use Line::Fn as Line;

pub use Warn::Fn as Warn;
