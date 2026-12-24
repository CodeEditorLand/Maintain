//! # Oracle::Record: the report schema types
//!
//! ## Contract
//!
//! - `Evidence`, `Parameter`, `Coverage`, `Kind`, `MemberKind`, `Member`,
//!   `Declaration` and `Report`: the declaration-surface report schema.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one type.

pub mod Coverage;

pub mod Declaration;

pub mod Evidence;

pub mod Kind;

pub mod Member;

pub mod MemberKind;

pub mod Parameter;

pub mod Report;
