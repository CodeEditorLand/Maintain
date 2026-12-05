
//! # Runtime::Root: the Land root resolver
//!
//! ## What this is
//!
//! The one resolver that finds the directory owning `Policy.json`, walking up
//! from the working directory to the first ancestor that carries it.
//!
//! ## Why it exists
//!
//! Every verb that reads the policy or a manifest must agree on which
//! directory is the Land root. A second guess would silently read a
//! different tree, so the walk lives here and every caller names it.
//!
//! ## What it refuses
//!
//! - A relative guess: the resolver returns an absolute path.
//! - A second resolver: the verb surface reaches `Root::Resolve::Fn`.
//! - A silent failure: a tree with no `Policy.json` is an error, not `.`.
//!
//! Schema index: `Root` declares the root resolver.

pub mod Resolve;
