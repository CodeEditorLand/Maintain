//! # Derive::Reverse::Sender::Scan: the file walk, comment stripping and call extraction behind the sender scan.
//!
//! ## Contract
//!
//! - `Mountain`: the Mountain source tree the sender scan reads.
//! - `Markers`: the reverse send helper names that mark a file as a sender
//!   file for the literal witness scan.
//! - `Strip_Comments`: remove Rust line and block comments without touching
//!   string literals.
//! - `Find_Calls`: find calls matching a pattern and split their top-level
//!   arguments.
//! - `Preceding_Chars`: the last `Count` characters before `Index`.
//! - `Preceding_Assignment`: find the last `let <Variable> = <rhs>;` before
//!   `Before`.
//! - `Walk`: collect every `.rs` file under `Dir`, sorted per directory.
//! - `Relative`: the slash-normalised path relative to `Root`.
//!
//! ## Limits
//!
//! - This is a comment-stripping, balanced-parenthesis extractor, not a Rust
//!   parser; `Derive::Reverse::Sender::Collect::Fn` owns the sender policy.
//!
//! Because: the walk and text scans are one shared mechanism for both the
//! sender key scan and the literal witness scan.

pub mod Find_Calls;

pub mod Markers;

pub mod Mountain;

pub mod Preceding_Assignment;

pub mod Preceding_Chars;

pub mod Relative;

pub mod Strip_Comments;

pub mod Walk;
