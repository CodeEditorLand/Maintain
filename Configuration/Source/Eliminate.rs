//! # Eliminate: inline single-use Rust `let` bindings
//!
//! ## What this is
//!
//! The AST inliner: it parses a Rust file with `syn`, finds every `let`
//! binding that is read exactly once, is never mutated, is never captured
//! by a closure and never runs inside a loop body, and puts the initialiser
//! where that one use site is.
//!
//! ## Why it exists
//!
//! A binding read once is a name the reader holds for no reason. Removing
//! it leaves the expression where it is used, which is where the reader
//! already looks.
//!
//! ## What it refuses
//!
//! - A second read: two uses keep the binding.
//! - A move hazard: a free variable consumed before the use site keeps it.
//! - A lost byte: the default path rewrites only the binding and its use.
//!
//! Schema index: `Eliminate` declares the single-use inliner.

pub mod Error;

pub mod Fallback;

pub mod Format;

pub mod Options;

pub mod Process;

pub mod Result;

pub mod Run;

pub mod Stats;

pub mod Transform;

pub mod TypeScript;
