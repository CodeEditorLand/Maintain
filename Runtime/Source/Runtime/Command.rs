//! # Runtime::Command: the one process seam
//!
//! ## Contract
//!
//! - `Schema index:` declares the process seam: `Has` (search-path lookup),
//!   `Limit` (deadline-bounded capture), `Output` (captured result), `Pipe`
//!   (standard-input capture), `Resolve` (bare-name executable resolution),
//!   `Run` (captured run), `Stream` (console-owning run), `Supervise`
//!   (debounced restart of a console-owning child) and `Version` (first version
//!   line).
//! - `MUST NOT` pass arguments through a shell: every child takes `Program` and
//!   `Args:&[&str]` as a list (mechanism: `std::process::Command::args`).
//! - `MUST NOT` treat a non-zero exit as an error: the captured entries return
//!   `Output::CommandOutputRow` with the code; only a failed spawn, a wait
//!   failure or a deadline is `Enum::Command` (mechanism: `Result` and
//!   `Output::CommandOutputRow`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//! - Does not cover every spawn in the crate:
//!   `Run::Lifecycle::Process::Orchestrate` starts the development child
//!   directly with `std::process::Command`.
//!
//! Schema index: `Command` declares the one process seam.

#[path = "Command/Has.rs"]
pub mod Has;

#[path = "Command/Limit.rs"]
pub mod Limit;

#[path = "Command/Output.rs"]
pub mod Output;

#[path = "Command/Pipe.rs"]
pub mod Pipe;

#[path = "Command/Resolve.rs"]
pub mod Resolve;

#[path = "Command/Run.rs"]
pub mod Run;

#[path = "Command/Stream.rs"]
pub mod Stream;

#[path = "Command/Supervise.rs"]
pub mod Supervise;

#[path = "Command/Version.rs"]
pub mod Version;
