//! # Test::Scenario: the Rust-owned scenario runner core
//!
//! ## Contract
//!
//! - One owner for Land's declarative test scenarios: the typed TOML `Model`,
//!   the `Schema` parser/validator/JSON Schema emitter, the `Adapter` protocols
//!   (DebugREPL TCP, HTTP, CDP over WebSocket, owned process launch and the
//!   packaged Mountain launch lifecycle), the `Log` reader (`exthost-run.json`
//!   pointer, run segment parser, appended slice reader, analyzer), `Fixture`
//!   workspace/Git/extension fixtures and named leases over
//!   `Hosted::Platform::Process`, the `Report` model and writers
//!   (`land.scenario-runner.report/1`), the `Runner` executor, `Builtin`
//!   declarative scenarios and the migrated `ProductionParity` plan.
//! - `Command::Fn` is the `Maintain Test --Scenario` / `--Scenario-Schema`
//!   entry point; the CLI only forwards parsed flags.
//! - `MUST` keep the external report schema and status vocabulary equal to the
//!   Node core so existing reports stay readable during the migration.
//! - `MUST` route process ownership through `Hosted::Platform::Process`,
//!   one-shot commands through `Hosted::Process`, and HTTP/WebSocket through
//!   the workspace `reqwest` and `tokio-tungstenite` crates.
//! - `MUST NOT` launch, stop or modify a product process from a pure plan or
//!   attach-only scenario.
//!
//! ## Limits
//!
//! - Playwright DOM automation stays in the external Node harness; Rust
//!   scenarios reach the same CDP endpoint through `Adapter::CDP`.
//! - The external Node lease and fixture factory remain the cross-process
//!   owners for lanes launched outside Maintain; the Rust runner owns
//!   in-process leases and workspace fixtures.
//!
//! Schema index: `Scenario` declares the runner children.

pub mod Adapter;

pub mod Assertion;

pub mod Builtin;

pub mod Cache;

pub mod Command;

pub mod Conformance;

pub mod Fixture;

pub mod Log;

pub mod Model;

pub mod Observer;

pub mod ProductionParity;

pub mod Report;

pub mod Runner;

pub mod Schema;
