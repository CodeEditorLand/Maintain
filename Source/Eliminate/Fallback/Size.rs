
//! # Eliminate::Fallback::Size: the default initialiser ceiling
//!
//! ## What this is
//!
//! The largest AST node count an initialiser may have and still be inlined
//! when no `--MaxSize` is given.
//!
//! ## Why it exists
//!
//! Inlining a large expression into a call site can hide a computation the
//! reader expected once. The ceiling is the shipped answer, and the parser
//! and the transform read the same number.
//!
//! ## What it refuses
//!
//! - A second literal: the value is stated once, here.
//! - An unbounded default: an oversized initialiser stays a binding.

/// The default maximum AST node count for an inlinable initialiser.
pub const Const:usize = 100;
