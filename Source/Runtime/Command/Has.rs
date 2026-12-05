
//! # Runtime::Command::Has: is a program on the search path
//!
//! ## What this is
//!
//! A predicate over `PATH`: whether a directory on it holds a file named
//! `Program`.
//!
//! ## Why it exists
//!
//! A verb that needs a tool asks this before it starts one, so a missing
//! tool becomes a refusal it can explain rather than a failed spawn.
//!
//! ## What it refuses
//!
//! - Executing the program to find out: the question is a file lookup.
//! - A cached answer: the path may change between calls.
//! - A silent true: an absent `PATH` is a false, not a guess.

/// Report whether a program can be found on the search path.
pub fn Fn(Program:&str) -> bool {
	let Paths = match std::env::var_os("PATH") {
		Some(Paths) => Paths,

		None => return false,
	};

	std::env::split_paths(&Paths)
		.any(|Directory| Directory.join(Program).is_file())
}
