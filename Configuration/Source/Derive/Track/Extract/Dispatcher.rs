//! # Derive::Track::Extract::Dispatcher: the dispatcher sequence and file readers.
//!
//! ## Contract
//!
//! - `Read`: read and parse one Rust file.
//! - `Order`: the `Try!`/`TryDeclining!` sequence, in source order, including a
//!   domain reached inside the generated `if` branch.
//! - `Collect`: collect the `Try!`/`TryDeclining!` names in one statement
//!   list.
//! - `Collect_Else`: collect from the `else` arm of a generated branch.
//! - `Function`: one named function in a file.
//! - `Find`: the outer `match MethodName` of one block.
//!
//! ## Limits
//!
//! - Reads top-level function declarations only; a nested match inside a
//!   handler cannot become an external operation.
//!
//! Because: the dispatcher's order and its outer match are one structural read
//! shared by `Fn` and `Compare`.

pub mod Collect;

pub mod Collect_Else;

pub mod Find;

pub mod Function;

pub mod Order;

pub mod Read;
