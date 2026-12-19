//! # Eliminate::Fallback: the values an inlining pass falls back to
//!
//! ## What this is
//!
//! The two defaults a pass uses when no flag states one: the glob that
//! selects the files, and the largest initialiser it will inline. The pass
//! count is not a default any more: the transform loops until no binding is
//! eligible, validating each rewrite as it goes.
//!
//! ## Why it exists
//!
//! The size ceiling decides what counts as a small expression; it is read by
//! the transform and by the argument parser, so one owner keeps the two
//! spellings from drifting apart.
//!
//! ## What it refuses
//!
//! - A second default: each value is stated once.
//! - A derived value: the export is `Const`, the path is the name.
//! - A silent change: these numbers are the shipped fallbacks.

pub mod Glob;

pub mod Size;
