//! # DeriveDiscard::Discard::Extract: every intentional null acknowledgement in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Record::ProjectRecordRow>, Vec<String>>`:
//!   parses the Rust source and returns one record per
//!   `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))` or
//!   `Discard::Ack::Fn(Reason::New("..."))` call site, with the literal reason
//!   and the file it was written in, sorted by (File, Reason) and deduplicated.
//! - `MUST` recognise the acknowledgement by its syntax (`syn::Expr::Call` with
//!   a path ending in `Discard::Ack::Fn`, `Ack::Fn`, `Discard::Ack` or `Ack`,
//!   whose single argument is a `Reason::DiscardReasonRow::New`, `Struct::New` or
//!   `Reason::New` call with a string literal first argument), never by a regex
//!   (mechanism: `syn::visit::Visit`).
//! - `MUST` also read call sites inside macro token streams
//!   (`Compositional::Trigger!` rows and `macro_rules!` bodies) because `syn`
//!   does not parse macro DSL bodies as expressions (mechanism: recursive
//!   `proc_macro2::TokenTree` scan).
//! - `MUST` return a deterministic result independent of source order
//!   (mechanism: sort by `File` then `Reason`, then `dedup`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Recognises only the `Ack::Fn(Reason::DiscardReasonRow::New("..."))`,
//!   `Ack::Fn(Reason::New("..."))` and `Ack(Reason::New("..."))` spellings. A
//!   reason built from a constant, a `format!`, or `Ack_With` yields no row.
//! - Token-scans macro bodies by identifier and literal position, not by
//!   parsing the macro grammar, so a macro that reorders the path segments or
//!   computes the reason text is missed.
//! - Does not prove a handler returns `null` at runtime; a syntactic call site
//!   is the evidence it records.
//!
//! Cohesive mechanism: `Fn`, the `Collector` visitor and the token scanner are
//! one selection pass over the parsed file and its macro token streams.

#[path = "Extract/Collector.rs"]
pub mod Collector;

#[path = "Extract/First_Literal.rs"]
pub mod First_Literal;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Path_Ends.rs"]
pub mod Path_Ends;

#[path = "Extract/Reason_Of.rs"]
pub mod Reason_Of;

#[path = "Extract/Scan_Ack.rs"]
pub mod Scan_Ack;

#[path = "Extract/Scan_Tokens.rs"]
pub mod Scan_Tokens;
