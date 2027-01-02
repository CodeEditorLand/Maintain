//! # Tools::TauriSurface::Validation::Check: validate the whole repository and return the shared-harness report.
//!
//! ## Contract
//!
//! - `Fn`: Validate the whole repository and return the shared-harness report.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Validate the whole repository and return the shared-harness report.
///
/// Registered as `tauri-surface` by `Validate::Registry`.
pub fn Fn(Root: &std::path::Path) -> ::ValidateModel::Report::Report {
	use ::ValidateModel::Report::Report;

	let Validated = ValidateRepository(Root);

	let mut Report = Report::New("tauri-surface");

	Report.Info(
		&format!(
			"registered commands: {} ({} unique wire names)",
			Validated.RegisteredCommands, Validated.RegisteredWireNames
		),
		"",
	);

	Report.Info(
		&format!(
			"required webview permissions: {}",
			match Validated.RequiredWebviewPermissions.is_empty() {
				true => String::from("(none)"),

				false => Validated.RequiredWebviewPermissions.join(", "),
			}
		),
		"",
	);

	Report.Info(&format!("static MIME rows: {}", Validated.MIMERows), "");

	Report.Info(
		&format!(
			"profile security projections: {} profiles, {} distinct surfaces",
			Validated.ProfileCount, Validated.ProfileSurfaces
		),
		"",
	);

	for Warning in &Validated.Warnings {
		Report.Warn(Warning, "");
	}

	for Error in &Validated.Errors {
		Report.Error(Error, "");
	}

	if Validated.Errors.is_empty() {
		Report.Pass("Tauri surface is fresh and valid", "");
	}

	Report
}

use crate::Tools::TauriSurface::Validation::Repository::Fn as ValidateRepository;
