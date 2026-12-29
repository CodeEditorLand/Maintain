//! # Test::Scenario::Adapter: the runner's protocol adapters
//!
//! ## Contract
//!
//! - Declares the adapter children: `REPL` (DebugREPL TCP line client), `HTTP`
//!   (bounded GET through `reqwest`), `CDP` (Chromium DevTools Protocol over
//!   `tokio-tungstenite` WebSocket), `Process` (one-shot command through
//!   `Hosted::Process`; owned long-lived child through
//!   `Hosted::Platform::Process`) and `Packaged` (the packaged Mountain launch
//!   lifecycle over `Fixture::Lease`, `ProductionParity::Environment` and
//!   `Process::Owned`).
//! - Every adapter is a thin transport over an existing owner crate; the
//!   scenario runner owns orchestration, deadlines and reporting.
//! - `Playwright`: the Playwright-over-CDP harness stays in the external Node
//!   tooling; Rust scenarios drive the same CDP endpoint through `CDP`, and the
//!   migration plan records the Node harness until its DOM checks move here.
//! - `MUST` keep adapters free of product policy: no adapter knows a scenario
//!   identifier, a lane name or a report shape.
//!
//! ## Limits
//!
//! - No Playwright module binding in Rust; DOM assertions over CDP use
//!   `Runtime.evaluate` expressions.

pub mod CDP;

pub mod HTTP;

pub mod Packaged;

pub mod Process;

pub mod REPL;
