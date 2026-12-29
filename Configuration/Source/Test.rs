//! # Test: the crate's own suite, and the tree-shake check over built output
//!
//! ## Contract
//!
//! - `MUST` run every command through the process seam `Runtime::Command`; this
//!   module declares no spawn site of its own (mechanism: `Run` calls
//!   `Runtime::Command::Run::Fn` only).
//! - Refuses a hidden suite: `Run` invokes the crate's own `cargo test` or
//!   `cargo check` (or the installed `carnage test` / `carnage check`
//!   accelerator), never a list of tests this crate maintains (mechanism:
//!   fixed argument list).
//! - Refuses a silent pass: a non-zero exit is reported and the verb fails
//!   (mechanism: `Result` in `Run`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Run` owns the cargo/Carnage
//!   wrapper and `Telemetry` owns the forbidden-symbol scan over built output.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Run;

pub mod Scenario;

pub mod Telemetry;
