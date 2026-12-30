//! # Query::Exchange::Request: answer one construction request and its stdin surface
//!
//! ## Contract
//!
//! - `Execute::Fn(Editor, Pin, Store, Request) -> Type<Reply>`: answers one
//!   `Query`, `Export` or `Consume` construction request and publishes its
//!   content-addressed record(s).
//! - `Run::Fn(Editor, Pin, Store) -> Type<()>`: reads one JSON request from
//!   stdin (bounded by `Intake::Contract::Limit::Const`) and writes one JSON
//!   reply to stdout.
//!
//! ## Limits
//!
//! - Does not establish compilation or qualification; the stage is
//!   `Materialized` only.
//!
//! Schema index: `Request` declares its two leaves.

pub mod Execute;

pub mod Run;
