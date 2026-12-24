//! # Repository::RemoteAccess::Access::GitHub: the one `gh` command seam
//!
//! ## Contract
//!
//! - `API::Fn(Args: &[String]) -> Result<(), String>`: run one `gh` command
//!   with `Args` through the crate command seam and return `Ok(())` on exit
//!   code `0`.
//! - `MUST` pass arguments as a list, never through a shell.
//! - Refuses a non-zero exit as `Err("exited <Code>")` (mechanism: `match` on
//!   `Done.Code`).
//! - Refuses a spawn failure as `Err` carrying the cause (mechanism: `Result`
//!   from `Command::Run::Fn` via `?`).
//!
//! ## Limits
//!
//! - Does not capture or return `gh` stdout or stderr.
//! - Does not choose a working directory other than the process's current
//!   directory.

pub mod API {
	//! # Repository::RemoteAccess::Access::GitHub::API: run one `gh` command through the seam
	//!
	//! ## Contract
	//!
	//! - `Fn(Args: &[String]) -> Result<(), String>`: run `gh` with `Args` in
	//!   the current directory and report a non-zero exit as an error carrying
	//!   the code.
	//!
	//! ## Limits
	//!
	//! - Does not return `gh` output; only the exit status is checked.

	/// Run one `gh` command through the crate's command seam.
	///
	/// # Errors
	///
	/// Returns the spawn error text or `exited <Code>` for a non-zero exit.
	pub fn Fn(Args:&[String]) -> Result<(), String> {
		let Borrowed:Vec<&str> =
			Args.iter().map(|Each| Each.as_str()).collect();

		let Done = Command::Run::Fn("gh", &Borrowed, Path::new("."))
			.map_err(|Cause| Cause.to_string())?;

		match Done.Code {
			0 => Ok(()),

			Code => Err(format!("exited {}", Code)),
		}
	}

	use std::path::Path;

	use crate::Runtime::Command;
}
