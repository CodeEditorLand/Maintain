//! # Format::Rule::Blank::Rust::Support::Scan: line scanning and string state
//!
//! ## Contract
//!
//! - Declares `Comment`, `Mid`, `OpenBraceMaxDepth` and `Read`: the line
//!   scanner, the string/comment state it carries and the comment fence.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub(in crate::Format::Rule::Blank::Rust) mod Comment;

pub(in crate::Format::Rule::Blank::Rust) mod Mid;

pub(in crate::Format::Rule::Blank::Rust) mod OpenBraceMaxDepth;

pub(in crate::Format::Rule::Blank::Rust) mod Read;
