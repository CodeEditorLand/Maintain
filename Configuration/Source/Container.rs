//! # Container: the optional development telemetry stack
//!
//! ## Contract
//!
//! - `Run::Fn(&Path, Verb::Enum) -> Type<()>`: brings the Jaeger telemetry
//!   compose stack up or down, or the Console collector stack up or down.
//! - `MUST` degrade gracefully when docker, a compose implementation or the
//!   compose file is absent: warn and return `Ok(())`.
//! - `MUST` never shell out: every docker invocation goes through
//!   `Runtime::Command::Run::Fn` with an argument list.
//!
//! ## Limits
//!
//! - Does not install docker or pull images.
//! - Does not start the ConsoleViewer image; `Maintain Console --Run` owns
//!   that.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Run;

pub mod Verb;
