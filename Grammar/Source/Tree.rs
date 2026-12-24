//! # Grammar::Tree: the `ModuleTree!` derivation expansion
//!
//! ## Contract
//!
//! - `Contract`, `Read` and `Emit`: the `ModuleTree!` declaration and its
//!   directory model, the recursive `.rs` scan and the emitted inline tree.
//!
//! ## Limits
//!
//! - One category router of `Grammar`; each leaf owns one item.

pub(crate) mod Contract;

pub(crate) mod Emit;

pub(crate) mod Read;
