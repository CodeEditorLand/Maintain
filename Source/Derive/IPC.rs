//! # Derive::IPC: one channel operation, read from its own source
//!
//! ## What this is
//!
//! The extraction context for protocol operations: one upstream module in, one
//! operation record out - its channel identity, its method, its parameters and
//! its result - with the types taken verbatim from the source text.
//!
//! ## Why it exists
//!
//! Every consumer of `localFilesystem.stat` today re-declares a piece of it:
//! Wind names the channel, Output names the command, Mountain names the wire
//! id, and the high-frequency table names it again. One extraction makes the
//! source the authority and the declarations projections of it.
//!
//! ## What it refuses
//!
//! - A guessed type: the record carries the annotation's own source text, so a
//!   type this vocabulary cannot name is still reported exactly.
//! - A missing declaration: an absent constant, class or method is an error,
//!   never an empty record.
//! - A semantic claim: `Effect` is not derived here; a caller that classifies
//!   an operation does so as declared policy.
//!
//! Schema index: `IPC` declares the extraction and its record.

pub mod Extract;

pub mod Identity;

pub mod Project;
