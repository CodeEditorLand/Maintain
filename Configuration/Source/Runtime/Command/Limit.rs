//! # Runtime::Command::Limit: run a program under a deadline
//!
//! ## Contract
//!
//! - `Fn::Fn(Program:&str, Args:&[&str], Cwd:&Path, Seconds:u64) ->
//!   Type<Struct>`: spawn `Program` with `Args` in `Cwd`, close standard input,
//!   capture stdout and stderr on two threads, and return the exit code and
//!   both streams; kill and reap the child after `Seconds` when `Seconds` is
//!   non-zero.
//! - `MUST` treat `Seconds == 0` as no deadline (mechanism: the early
//!   `Child.wait()` branch in `Wait::Fn`).
//! - `MUST` drain stdout and stderr concurrently so a child writing more than a
//!   pipe buffer cannot deadlock (mechanism: two `std::thread::spawn` readers).
//! - `MUST` kill and reap a child that passes the deadline and return
//!   `Err(Enum::Command)` naming the program and timeout (mechanism:
//!   `Child.kill()`, `Child.wait()` and `Result`).
//! - `MUST` return `Err(Enum::Command)` only when the program cannot be
//!   spawned, waiting fails or the deadline expires; a non-zero exit is
//!   returned as `Code` (mechanism: `Result` and `Output::Struct`).
//! - Refuses a shell: `Program` and `Args` are passed as a list (mechanism:
//!   `std::process::Command::args`).
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's directory
//!   (mechanism: `Resolve::Fn::Fn` and `Shell::Environment::Path::Fn`).
//!
//! ## Limits
//!
//! - Does not bound the captured output size; both streams are read into memory
//!   in full.
//! - Does not enforce a deadline when `Seconds` is zero.
//!
//! Implementation detail: `Wait::Fn` waits for the child and enforces the
//! deadline; `Drain::Fn` reads one captured stream to its end. Both are used by
//! `Fn::Fn` alone.
//!
//! Schema index: `Limit` declares its three leaves.

pub mod Drain;

pub mod Fn;

pub mod Wait;
