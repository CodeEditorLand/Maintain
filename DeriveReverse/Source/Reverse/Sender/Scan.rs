//! # DeriveReverse::Reverse::Sender::Scan: the file walk, comment stripping and call extraction behind the sender scan.
//!
//! ## Contract
//!
//! - `Mountain`: the Mountain source tree the sender scan reads.
//! - `Markers`: the reverse send helper names that mark a file as a sender file
//!   for the literal witness scan.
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
//!   parser; `DeriveReverse::Reverse::Sender::Collect::Fn` owns the sender
//!   policy.
//!
//! Because: the walk and text scans are one shared mechanism for both the
//! sender key scan and the literal witness scan.

#[path = "Scan/Find_Calls.rs"]
pub mod Find_Calls;

#[path = "Scan/Markers.rs"]
pub mod Markers;

#[path = "Scan/Mountain.rs"]
pub mod Mountain;

#[path = "Scan/Preceding_Assignment.rs"]
pub mod Preceding_Assignment;

#[path = "Scan/Preceding_Chars.rs"]
pub mod Preceding_Chars;

#[path = "Scan/Relative.rs"]
pub mod Relative;

#[path = "Scan/Strip_Comments.rs"]
pub mod Strip_Comments;

#[path = "Scan/Walk.rs"]
pub mod Walk;
