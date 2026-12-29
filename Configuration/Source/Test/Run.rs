//! # Test::Run: run the crate's tests, or check it, through Carnage or cargo
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Check>, <DryRun>) -> Type<()>`: runs `carnage check` when
//!   `Check` is true and `carnage test` otherwise from `LandRoot` when
//!   `carnage` resolves on `PATH`, otherwise runs `cargo check` / `cargo test`;
//!   reprints both streams, and fails on a non-zero exit.
//! - `MUST` fall back to `cargo` when `carnage` is absent from `PATH`
//!   (mechanism: `Runtime::Command::Has::Fn` selects the program).
//! - `MUST` spawn only through `Runtime::Command::Run::Fn` (mechanism: single
//!   call site).
//! - `MUST NOT` run when `DryRun` is true: prints the command and returns
//!   `Ok(())` (mechanism: `if DryRun` early return).
//! - Refuses a non-zero exit: returns `Enum::Refused` naming the selected
//!   program, subcommand and code (mechanism: `match` on `Done.Code`).
//!
//! ## Limits
//!
//! - Does not select tests; runs the crate's own `cargo test` or `cargo check`
//!   only.
//! - Uses the external `cargo` or optional `carnage` toolchain; there is no
//!   in-process Rust test runner.
//! - Does not capture or filter the child output; both streams are reprinted
//!   verbatim.
//! - Does not configure Carnage: a missing daemon or driver is Carnage's own
//!   fallback path.

/// The program that runs the requested Cargo operation: Carnage when it is on
/// `PATH`, Cargo otherwise.
fn Select_Program(Carnage:bool) -> &'static str {
	match Carnage {
		true => "carnage",

		false => "cargo",
	}
}

/// Run the crate's tests, or check it, from the Land root.
///
/// # Errors
///
/// Returns `Err` when the selected cargo or Carnage process cannot be started
/// or exits non-zero.
pub fn Fn(LandRoot:&Path, Check:bool, DryRun:bool) -> Type<()> {
	let Args:[&str; 1] = match Check {
		true => ["check"],

		false => ["test"],
	};

	let Program = Select_Program(Command::Has::Fn("carnage"));

	println!("  run\t{} {}\t{}", Program, Args[0], LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Done = ::Runtime::Command::Run::Fn(Program, &Args, LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(Enum::Refused(format!(
				"{} {} exited {}",
				Program, Args[0], Code
			)))
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::Select_Program;

	#[test]
	fn Installed_Carnage_Is_Selected_And_Absent_Carnage_Falls_Back_To_Cargo() {
		assert_eq!("carnage", Select_Program(true));

		assert_eq!("cargo", Select_Program(false));
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command;
