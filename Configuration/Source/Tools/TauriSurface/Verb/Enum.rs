//! # Tools::TauriSurface::Verb::Enum: generate the artefacts or validate the committed Tauri security surface (`Generate`, `Verify`, `Certificate`), parsed by clap.
//!
//! ## Contract
//!
//! - `Enum`: generate the artefacts or validate the committed Tauri security
//!   surface (`Generate`, `Verify`, `Certificate`), parsed by clap.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Generate the artefacts, or validate the committed surface.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum Enum {
	/// Write changed artefacts; `--Check` fails when any would change.
	#[command(name = "Generate")]
	Generate {
		/// Report stale artefacts and exit 1 instead of writing.
		#[arg(long = "Check", alias = "check")]
		Check: bool,
	},

	/// Read-only validation of the generated Tauri security surface.
	#[command(name = "Verify")]
	Verify,

	/// Print the shared `Hosted::Derivation::Certificate` provenance for
	/// this domain, optionally writing it to a file.
	#[command(name = "Certificate")]
	Certificate {
		/// Write the certificate JSON to this path instead of stdout.
		#[arg(long = "Out", alias = "out")]
		Out: Option<std::path::PathBuf>,
	},
}
