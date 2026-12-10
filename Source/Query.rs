//! # Query: the identity, derived through a tracked query graph
//!
//! ## What this is
//!
//! One narrow Salsa-backed vertical: an input carrying an identity record, one
//! tracked query that derives its build key, and the database that memoises it.
//!
//! ## Why it exists
//!
//! The identity kernel answers what a computation means; Salsa answers when it
//! must run again. Keeping the two apart means the bootstrap build script stays
//! free of an incremental database while the same kernel can later be driven by
//! tracked queries, and a test can prove both paths agree.
//!
//! ## What it refuses
//!
//! - An effect in a query: a tracked function derives a value and never writes,
//!   spawns or mutates, so Salsa cannot memoise a side effect.
//! - A Salsa identity as a Land identity: the database's revisions and entity
//!   ids are mechanics and never enter a fingerprint.
//! - A second kernel: every digest here is taken by `Identity::Fingerprint`.
//! - A default build: this context is behind the `Query` feature, so a plain
//!   `cargo build` compiles neither Salsa nor this module.
//!
//! Schema index: `Query` declares the tracked-query context of the crate.

pub mod Build;

pub mod Database;

pub mod Input;

pub mod Demand;

pub mod Exchange;
