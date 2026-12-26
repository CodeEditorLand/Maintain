//! # Runtime::Command::Has: is a program on the search path
//!
//! ## Contract
//!
//! - `Fn(Program:&str) -> bool`: report whether `Program` resolves on `PATH`
//!   with the host's executable suffixes (`.exe`, `.cmd`, ... on Windows; the
//!   literal name elsewhere).
//! - `MUST` return `false` when `PATH` is absent or unset (mechanism:
//!   `Resolve::Path::Fn` returns `None`).
//! - `MUST` check the live `PATH` on every call, not a cached list (mechanism:
//!   `std::env::var_os` is read per call).
//! - Refuses to execute the program to find out: the test is
//!   `Candidate.is_file()` (mechanism: `Resolve::Path::Fn`).
//!
//! ## Limits
//!
//! - Does not check that the file is executable; a non-executable file named
//!   `Program` still returns true.
//! - Does not search the current directory unless it is on `PATH`.

/// Report whether a file named `Program` is on the search path.
pub fn Fn(Program:&str) -> bool {

	crate::Runtime::Command::Resolve::Path::Fn(Program).is_some()
}
