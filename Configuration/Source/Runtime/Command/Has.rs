//! # Runtime::Command::Has: is a program on the search path
//!
//! ## Contract
//!
//! - `Fn(Program:&str) -> bool`: report whether any directory in `PATH`
//!   contains a file named `Program`.
//! - `MUST` return `false` when `PATH` is absent or unset (mechanism:
//!   `Take_Some_Or(..., return false)`).
//! - `MUST` check the live `PATH` on every call, not a cached list (mechanism:
//!   `std::env::var_os` is read per call).
//! - Refuses to execute the program to find out: the test is
//!   `Directory.join(Program).is_file()` (mechanism: `is_file`).
//!
//! ## Limits
//!
//! - Does not check that the file is executable; a non-executable file named
//!   `Program` still returns true.
//! - Does not append executable extensions; `Program` is matched literally.
//! - Does not search the current directory unless it is on `PATH`.

/// Report whether a file named `Program` is on the search path.
pub fn Fn(Program:&str) -> bool {

	let Paths = M!(Take_Some_Or(std::env::var_os("PATH"), Paths, return false));

	std::env::split_paths(&Paths)
		.any(|Directory| Directory.join(Program).is_file())
}
