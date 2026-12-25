//! # Build::Transaction::Mountain::Fact::Agent: Mountain's agent directories from Rest's facts
//!
//! ## Contract
//!
//! - `EmitAgentDirectories(&mut Build) -> Result<(), Box<dyn
//!   std::error::Error>>`: read `../Rest/Generated/Fact/promptLocations.json`
//!   (Rest's compile-time reflection of `promptFileLocations.ts`) into the one
//!   shared record `Common::Agent::Directory::Type::Row::Struct`, join every
//!   row with `Common::Agent::Directory` policy and extras, and write
//!   `Configuration/Generated/Rest/AgentDirectories.rs`.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text; every
//!   row carries its `Origin` pointer into the upstream source.
//! - `MUST` keep the upstream paths out of this file: only the fact path and
//!   the policy selectors are literals (mechanism: the join over
//!   `Common::Agent::Directory::Type::Row::Struct`).
//! - `MUST` refuse a missing fact instead of reusing a stale generated file
//!   (mechanism: `Require_Fact` returns `Err` and `EmitAgentDirectories`
//!   propagates it).
//! - Refuses a fact file that cannot be read or parsed (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer paths itself; Rest owns the upstream scan.
//! - Does not create the directories; Mountain's `AppLifecycle` reads the
//!   generated `Rows`.

pub mod Facts;

pub mod File;

pub mod EmitAgentDirectories;

pub mod Fn;
