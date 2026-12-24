//! # Derive::Registration::Extract::Call: the callee, member and argument readers of one registration call.
//!
//! ## Contract
//!
//! - `Callee`: the name a callee expression denotes.
//! - `Member`: the object an expression is a member of, when it is one.
//! - `Name`: the name an argument denotes, qualified when it is a member
//!   expression.
//! - `Record`: record one registration call.
//!
//! ## Limits
//!
//! - Reads identifier and static-member expressions only; a computed callee or
//!   argument yields no record.
//!
//! Because: the registration extraction and its receipt count share one reader
//! of registration call shapes.

pub mod Callee;

pub mod Member;

pub mod Name;

pub mod Record;
