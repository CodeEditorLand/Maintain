//! # Update: the dependency update pass and the values it decides
//!
//! ## What this is
//!
//! The update context: the seven operations the `Update` command
//! dispatches, the plan a run decides and the record of carrying it out,
//! the tooling inventory the pass cannot work without, and the functions
//! that plan, print, apply, verify and report.
//!
//! ## Why it exists
//!
//! An update pass answers three questions in three places, and the order
//! between them is the design: what will happen (a plan, computed without
//! touching the disk), whether one particular write is allowed (one
//! refusal rule, asked by the plan), and what actually happened (the
//! apply, which runs every command before it writes anything). Keeping
//! the three answers under one context means the verb, the plan and the
//! refusal cannot drift apart.
//!
//! ## What it refuses
//!
//! - A second spawn site: every program a plan names runs through
//!   `Runtime::Command`, never from here.
//! - A plan that writes: building one reads manifests, the lock file and the
//!   policy, and nothing else.
//! - A silent skip: every entry a run saw and left alone is a `Refusal`
//!   carrying the reason it was left alone.
//!
//! Schema index: `Update` declares the update context of the crate.

pub mod Apply;

pub mod Ecosystem;

pub mod Plan;

pub mod Refuse;

pub mod Require;

pub mod Run;

pub mod Show;

pub mod Tools;

pub mod Verb;

pub mod Verify;

pub mod Workspace;
