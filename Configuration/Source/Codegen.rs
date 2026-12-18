//! # Codegen: the four generators over the Land tree
//!
//! ## What this is
//!
//! The codegen context: the closed set of operations, the values the
//! generators read and write, the four generators themselves, the dispatch
//! that honours `--DryRun` once, and the renderer that prints the list.
//!
//! ## Why it exists
//!
//! Four generators ask four different questions about the same tree, and
//! every one of them needs the same two things: the root, and the answer to
//! whether this run may write. Putting the dispatch in one place means
//! `--DryRun` is honoured once for every generator instead of being
//! re-implemented per generator, and a new generator is one arm the
//! compiler insists on rather than a second entry point.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every generator reads the same
//!   one.
//! - A private dry run: every arm receives the flag and decides with it.
//! - A second spawn site: the arms reach programs through their own modules,
//!   which reach `Runtime::Command`.
//!
//! Schema index: `Codegen` declares the codegen context of the crate.

pub mod Contract;

pub mod Emit;

pub mod Identity;

pub mod NodeShim;

pub mod SwallowRules;

pub mod Product;

pub mod Reconcile;

pub mod Route;

pub mod RouteManifest;

pub mod Run;

pub mod Show;

pub mod Sync;

pub mod Table;

pub mod Tier;

pub mod Verb;
