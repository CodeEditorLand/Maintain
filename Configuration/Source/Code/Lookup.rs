//! # Code::Lookup: read declarations from the store and print holes
//!
//! ## Contract
//!
//! - `Rows::Fn`, `One::Fn`, `Type::Fn`, `Member::Fn`, `Hole::Fn`, `Schema::Fn`
//!   and `Meaning::Fn`: the schema lookups and their hole candidates.
//!
//! ## Limits
//!
//! - One category router of `Code`; each leaf owns one function.

pub mod Hole;

pub mod Meaning;

pub mod Member;

pub mod One;

pub mod Rows;

pub mod Schema;

pub mod Type;
