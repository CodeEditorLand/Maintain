//! # Runtime::Command::Limit: run a program under a deadline
//!
//! ## Contract
//!
//! - `Fn::Fn(Program:&str, Args:&[&str], CWD:&Path, Seconds:u64) ->
//!   Type<Struct>`: spawn `Program` with `Args` in `CWD`, close standard input,
//!   capture stdout and stderr through `Hosted::Process::Run::Block`, and
//!   return the exit code and both streams; terminate the process tree and reap
//!   the child after `Seconds` when `Seconds` is non-zero.
//! - `MUST` treat `Seconds == 0` as no deadline (mechanism: the early `Seconds
//!   > 0` guard before setting `Specification.Timeout`).
//! - `MUST` drain stdout and stderr concurrently so a child writing more than a
//!   pipe buffer cannot deadlock (mechanism: the two concurrent Hosted
//!   readers).
//! - `MUST` kill and reap a child that passes the deadline and return
//!   `Err(Enum::Command)` naming the program and timeout (mechanism:
//!   `Hosted::Process::Status::Status::TimedOut` mapped to the legacy message).
//! - `MUST` return `Err(Enum::Command)` only when the program cannot be
//!   spawned, waiting fails or the deadline expires; a non-zero exit is
//!   returned as `Code` (mechanism: `Result` and `Output::CommandOutputRow`).
//! - Refuses a shell: `Program` and `Args` are passed as a list (mechanism:
//!   `std::process::Command::args`).
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's directory
//!   (mechanism: `Resolve::Fn::Fn` and `Shell::Environment::Path::Fn`).
//!
//! ## Limits
//!
//! - Does not bound the captured output size; `OutputLimit: usize::MAX` keeps
//!   the legacy unbounded capture while still draining concurrently.
//! - Does not enforce a deadline when `Seconds` is zero.
//! - The total deadline starts before spawn, so spawn time counts against
//!   `Seconds`.
//!
//! Schema index: `Limit` declares its one leaf.

#[path = "Limit/Fn.rs"]
pub mod Fn;
