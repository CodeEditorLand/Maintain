//! # Eliminate::Fallback: the values an inlining pass falls back to
//!
//! ## What this is
//!
//! The three defaults a pass uses when no flag states one: how many passes a
//! file may take, the glob that selects the files, and the largest
//! initialiser it will inline.
//!
//! ## Why it exists
//!
//! The pass ceiling decides when a file is given up on and the size ceiling
//! decides what counts as a small expression. Both are read by the transform
//! and by the argument parser, so one owner keeps the two spellings from
//! drifting apart.
//!
//! ## What it refuses
//!
//! - A second default: each value is stated once.
//! - A derived value: the export is `Const`, the path is the name.
//! - A silent change: these numbers are the shipped fallbacks.

/// The maximum number of iterative elimination passes per file.
pub const Const:usize = 100;

pub mod Glob;

pub mod Size;
