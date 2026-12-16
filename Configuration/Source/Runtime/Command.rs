//! # Runtime::Command: the one process seam
//!
//! ## What this is
//!
//! Every way `Maintain` starts an external program: captured, streamed,
//! deadline-bounded, and the two questions a verb asks before it starts one
//! (is it on the search path, and what version is it). `Output` is the
//! captured result.
//!
//! ## Why it exists
//!
//! Land drives cargo, pnpm, ncu, git and a few other programs, and every one
//! of them needs the same four decisions: which program, which arguments,
//! which directory, and what to do with the result. Making that one module
//! means a verb cannot pick its own working directory, cannot forget to
//! capture a stream, and cannot start a process behind a test's back.
//!
//! This is the only subtree in the crate that may spawn a process.
//!
//! ## What it refuses
//!
//! - A shell: the program and its arguments are passed as a list, so no
//!   argument is ever re-parsed by a shell.
//! - Inheritance by default: the captured seam closes standard input, so a verb
//!   cannot block on a prompt.
//! - An error for a non-zero exit: the code is returned as data. Only a program
//!   that could not be started is an error.
//!
//! Schema index: `Command` declares the one process seam.

pub mod Has;

pub mod Limit;

pub mod Output;

pub mod Pipe;

pub mod Run;

pub mod Stream;

pub mod Version;
