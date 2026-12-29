//! # Derive::Registration::Extract::Walk: the statement, body and expression walk of the registration reader.
//!
//! ## Contract
//!
//! - `Statement`: walk one statement.
//! - `Body`: walk one function body.
//! - `Expression`: walk one expression, recording registrations.
//!
//! ## Limits
//!
//! - Walks top-level expression statements and function bodies reached from
//!   top-level or exported function declarations only.
//!
//! Because: the statement, body and expression walk is one traversal shared by
//! the registration extraction and its receipt count.

#[path = "Walk/Body.rs"]
pub mod Body;

#[path = "Walk/Expression.rs"]
pub mod Expression;

#[path = "Walk/Statement.rs"]
pub mod Statement;
