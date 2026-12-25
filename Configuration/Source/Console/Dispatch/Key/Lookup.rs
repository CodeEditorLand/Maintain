//! # Console::Dispatch::Key::Lookup: Lookup category router
//!
//! ## Contract
//!
//! - Declares the `Lookup` children of `Console::Dispatch::Key`: `Keys`, `Key`,
//!   `Eval`, `Query`, `Corpus`; each is read from `Key/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Keys.rs"]
pub mod Keys;

#[path = "Key.rs"]
pub mod Key;

#[path = "Eval.rs"]
pub mod Eval;

#[path = "Query.rs"]
pub mod Query;

#[path = "Corpus.rs"]
pub mod Corpus;
