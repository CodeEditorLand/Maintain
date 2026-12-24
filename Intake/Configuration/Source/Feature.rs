//! # Feature: the mechanism graph, resolved to a Cargo feature list
//!
//! ## Contract
//!
//! - `Contract::Graph::Const`: the constant table of mechanisms and their
//!   direct requirements.
//! - `Contract::Known::Fn() -> Vec<&'static str>`: every mechanism in `Graph`,
//!   sorted.
//! - `Mechanism::Resolve::Fn(Required:&[&str]) -> Result<Vec<String>, String>`:
//!   the transitive closure of `Required`, sorted and deduplicated.
//! - `Contract::Line::Fn(Required:&[&str]) -> Result<String, String>`: the
//!   comma-separated feature list a manifest or command line takes.
//! - `Contract::Manifest::Fn(Required:&[&str], Path:&str) -> Result<String,
//!   String>`: the `[build-dependencies]` line for one Element's manifest.
//! - `MUST` refuse an empty request, an unknown mechanism and a graph that does
//!   not terminate within depth 32 (mechanism: `Result` `Err` arms).
//!
//! ## Limits
//!
//! - Does not write a manifest; `Manifest` only returns the line.
//! - Detects a cycle by a depth cap of 32, not by exact cycle tracking.
//! - Has no dependencies of its own.
//!
//! Because: a generated graph would need a build step of its own, which is
//! the problem this module exists to avoid.
//!
//! Cohesive mechanism: `Contract::Graph::Const`, `Known`, `Resolve`, `Line`,
//! `Manifest` and `Closure` share the one mechanism table; splitting the table
//! from the traversal would duplicate or hide it.
//!
//! Schema index: `Feature` declares the mechanism table and its traversal; each
//! leaf owns one constant or function.

pub mod Contract;

pub mod Mechanism;
