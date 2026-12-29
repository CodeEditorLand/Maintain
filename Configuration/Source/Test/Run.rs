//! # Test::Run: run the crate's tests, or check it, through cargo
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Check>, <DryRun>) -> Type<()>`: runs `cargo check` when
//!   `Check` is true and `cargo test` otherwise from `LandRoot`, reprints both
//!   streams, and fails on a non-zero exit.
//! - `MUST` spawn only through `Runtime::Command::Run::Fn` (mechanism: single
//!   call site).
//! - `MUST NOT` run when `DryRun` is true: prints the command and returns
//!   `Ok(())` (mechanism: `if DryRun` early return).
//! - Refuses a non-zero exit: returns `Enum::Refused` naming the subcommand and
//!   code (mechanism: `match` on `Done.Code`).
//!
//! ## Limits
//!
//! - Does not select tests; runs the crate's own `cargo test` or `cargo check`
//!   only.
//! - Uses the external `cargo` toolchain; there is no in-process Rust test
//!   runner.
//! - Does not capture or filter the child output; both streams are reprinted
//!   verbatim.

/// Run the crate's tests, or check it, from the Land root.
///
/// # Errors
///
/// Returns `Err` when the cargo process cannot be started or exits non-zero.
pub fn Fn(LandRoot:&Path, Check:bool, DryRun:bool) -> Type<()> {
	let Args:[&str; 1] = match Check {
		true => ["check"],

		false => ["test"],
	};

	println!("  run\tcargo {}\t{}", Args[0], LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Done = crate::Runtime::Command::Run::Fn("cargo", &Args, LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(Enum::Refused(format!("cargo {} exited {}", Args[0], Code)))
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
