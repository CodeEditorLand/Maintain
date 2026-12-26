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
//!   `Output::Struct` with the code; only a failed spawn, a wait failure or a
//!   deadline is `Enum::Command` (mechanism: `Result` and `Output::Struct`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//! - Does not cover every spawn in the crate:
//!   `Run::Lifecycle::Process::Orchestrate` starts the development child
//!   directly with `std::process::Command`.
//!
//! Schema index: `Command` declares the one process seam.

pub mod Has;

pub mod Limit;

pub mod Output;

pub mod Pipe;

pub mod Resolve;

pub mod Run;

pub mod Stream;

pub mod Supervise;

pub mod Version;
