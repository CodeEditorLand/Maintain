//! # Eliminate::Fallback::Glob: the default file pattern
//!
//! ## What this is
//!
//! The glob an inlining pass reads when no `--Glob` is given.
//!
//! ## Why it exists
//!
//! Every Rust or script file under the root is a candidate, and the same string
//! is the parser's default, so the flag and the fallback are one literal.
//!
//! ## What it refuses
//!
//! - A second literal: the value is stated once, here.
//! - A widened default: only Rust and script source is selected.

/// The glob pattern used when no explicit pattern is supplied.
pub const Const:&str = "**/*.{rs,ts,tsx,js,jsx,mjs,cjs}";
