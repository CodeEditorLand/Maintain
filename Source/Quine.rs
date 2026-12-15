//! # Quine: a source file parsed at compile time by the Source! macro
//!
//! `StoreNotice::Source!` reads the file named by its literal, parses it with
//! `syn` inside the proc macro, and emits `Source::{PATH, COUNT, ITEMS}` from the
//! actual AST: file system -> syntax -> AST -> tokens -> this crate.

StoreNotice::Source!("../../Shared/Store/Source/Eval.rs");
