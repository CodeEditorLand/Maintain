//! # Feature::Contract: the mechanism graph and its answers
//!
//! ## Contract
//!
//! - `Graph::Const`, `Known::Fn`, `Line::Fn` and `Manifest::Fn`: the mechanism
//!   table, its sorted names, the comma-separated feature list and the
//!   manifest line.
//!
//! ## Limits
//!
//! - One category router of `Feature`; each leaf owns one item.

pub mod Graph;

pub mod Known;

pub mod Line;

pub mod Manifest;
