//! # Code: the typed code mode of the Console
//!
//! ## Contract
//!
//! - `Entry::Eval::Fn(Store:&Path, Line:&str, Watched:&mut usize) ->
//!   Result<(), String>`: split `Line` on top-level `;` and evaluate each
//!   segment against the store; `abilities` lists the registered forms.
//! - `MUST` split only on `;` outside quotes and brackets, so TypeScript
//!   snippets keep their semicolons.
//! - `MUST` resolve every form through the generated
//!   `Console::Commands::Classify` registry, never a hand-written list.
//! - Refuses an unknown form by printing the form and pointing at `abilities`
//!   (mechanism: `match` `None` arm).
//! - Refuses a name the store does not hold with a hole and its candidates,
//!   never a guess (mechanism: lookup `match`).
//!
//! ## Limits
//!
//! - Does not parse TypeScript or Rust semantics beyond the syntactic summary
//!   `Syntactic` returns; member and walk edges are name-based.
//! - Does not persist state; it reads the store and prints.
//!
//! Because: code mode answers type questions over the same derived schema
//! the Console reads, without leaving the store.
//!
//! Schema index: `Code` declares the evaluation entry, the lookup forms and the
//! `feature`/`when`/`land`/`walk` forms; each leaf owns one function.

pub mod Entry;

pub mod Form;

pub mod Lookup;
