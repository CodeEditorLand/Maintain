//! # Eliminate::Process: file discovery and per-file rewriting
//!
//! ## What this is
//!
//! The walk: compile the glob into a matcher, collect the files it selects
//! under the root, and hand each one to the transform, writing the result
//! back unless the pass is a dry run.
//!
//! ## Why it exists
//!
//! Matching, discovery and rewriting fail for different reasons, so each is
//! its own file. The order is the contract: a file is read once, transformed
//! once and counted once.
//!
//! ## What it refuses
//!
//! - A second walk: `Collect` is the only directory reader.
//! - A silent write: `File` writes only when the pass is not a dry run.
//! - A hidden failure: the first error stops the run.
//!
//! Schema index: `Process` declares the tree walk.

pub mod Collect;

pub mod File;

pub mod Glob;

pub mod Run;
