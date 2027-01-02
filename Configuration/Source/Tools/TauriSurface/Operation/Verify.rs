//! # Tools::TauriSurface::Operation::Verify: print the standalone `TauriSurface Verify` report and return its exit code.
//!
//! ## Contract
//!
//! - `Fn`: Print the standalone `TauriSurface Verify` report and return its
//!   exit code.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Print the standalone `TauriSurface Verify` report and return its exit code.
pub(in crate::Tools::TauriSurface) fn Fn(Root: &std::path::Path) -> i32 {
	let Validated = ValidateRepository(Root);

	println!("Tauri surface validation");

	println!(
		"  registered commands: {} ({} unique wire names)",
		Validated.RegisteredCommands, Validated.RegisteredWireNames
	);

	println!(
		"  required webview permissions: {}",
		match Validated.RequiredWebviewPermissions.is_empty() {
			true => String::from("(none)"),

			false => Validated.RequiredWebviewPermissions.join(", "),
		}
	);

	println!("  static MIME rows: {}", Validated.MIMERows);

	println!(
		"  profile security projections: {} profiles, {} distinct surfaces",
		Validated.ProfileCount, Validated.ProfileSurfaces
	);

	for Warning in &Validated.Warnings {
		println!("warning: {Warning}");
	}

	for Error in &Validated.Errors {
		eprintln!("error: {Error}");
	}

	if Validated.Errors.is_empty() {
		println!("OK");

		0
	} else {
		eprintln!("FAILED: {} error(s)", Validated.Errors.len());

		1
	}
}

use crate::Tools::TauriSurface::Validation::Repository::Fn as ValidateRepository;
