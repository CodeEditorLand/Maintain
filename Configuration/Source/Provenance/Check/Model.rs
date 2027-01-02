//! # Provenance::Check::Model: typed provenance finding, finding class and coverage shapes
//!
//! ## Contract
//!
//! - `Kind`: the closed typed classification of every provenance finding
//!   (stale, drifted, missing, extra, unknown, invalid, metadata, header,
//!   certificate and coverage) with `As_Str`, `From_Problem_Code` and
//!   `Display` leaves.
//! - `Finding`: one named provenance problem (`ID`, typed `Kind`, `Path`,
//!   `Detail` and the exact `Regen` command) with the `New` constructor leaf.
//! - `Coverage`: per-row artifact coverage counts and the `Measure` method
//!   leaf.
//!
//! ## Limits
//!
//! - Pure value shapes; checking and classification stay in the sibling
//!   `Verify`, `Context` and `Ledger` categories.

pub mod Coverage;

pub mod Finding;

pub mod Kind;
