//! # Code::Entry: evaluate a code-mode line and print the form list
//!
//! ## Contract
//!
//! - `Eval::Fn`, `Segments::Fn`, `Eval_One::Fn`, `Help::Fn`, `Abilities::Fn`:
//!   the evaluation entry, the top-level `;` split and the form list.
//!
//! ## Limits
//!
//! - One category router of `Code`; each leaf owns one function.

pub mod Abilities;

pub mod Eval;

pub mod Eval_One;

pub mod Help;

pub mod Segments;
