//! # Derive::IPC::Project: the operation record a consumer reads
//!
//! ## What this is
//!
//! The canonical shape of one protocol operation: schema, identity, invocation,
//! parameters, result and cancellation, in declaration order.
//!
//! ## Why it exists
//!
//! The record is what a Plan carries and what an identity is sealed over, so
//! its field order is its canonical order. A map would make key order part of
//! the identity and a projection would make the reader's shape the authority.
//!
//! ## What it refuses
//!
//! - A revision field: a branch move that changes no bytes must not change the
//!   semantic record.
//! - An inferred effect: classification is policy, and the record states that
//!   it is absent rather than inventing one.
//!
//! Schema index: `Project` declares the record's parts.

pub mod Cancellation;

pub mod Operation;

pub mod Outcome;

pub mod Parameter;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Protocol.Operation/0";
