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

#[path = "Call/Callee.rs"]
pub mod Callee;

#[path = "Call/Member.rs"]
pub mod Member;

#[path = "Call/Name.rs"]
pub mod Name;

#[path = "Call/Record.rs"]
pub mod Record;
