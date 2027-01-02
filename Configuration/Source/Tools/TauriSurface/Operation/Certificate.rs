//! # Tools::TauriSurface::Operation::Certificate: emit the shared Deriver certificate for the Tauri surface domain.
//!
//! ## Contract
//!
//! - `Fn`: Emit the shared Deriver certificate for the Tauri surface domain.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Emit the shared Deriver certificate for the Tauri surface domain.
pub(in crate::Tools::TauriSurface) fn Fn(
	Root: &std::path::Path,

	Out: Option<std::path::PathBuf>,
) -> Result<i32, String> {
	let Outcome = match crate::Tools::Derive::DeriveTauriSurface(Root) {
		Ok(Outcome) => Outcome,

		Err(Cause) => {
			eprintln!("error: {Cause:?}");

			return Ok(1);
		},
	};

	let Text = Hosted::Provenance::Emit::JSON(&Outcome.Certificate)
		.map_err(|Cause| format!("certificate serialisation: {Cause}"))?;

	match Out {
		Some(Path) => {
			Hosted::File::Writes::WriteChanged::Fn(&Path, &Text)
				.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			println!("wrote {}", Path.display());
		},

		None => print!("{Text}"),
	}

	Ok(0)
}
