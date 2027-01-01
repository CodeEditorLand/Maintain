//! # AssetTables::Derive: the shared-derivation domain adapter
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.AssetTables"` and `VERSION = "asset-tables/2"`.
//! - `Input { Root }` is the Land root; `Fingerprint` hashes the domain id,
//!   version, every `Hosted::MIME::FromExtension::ROWS` row, the MIME source
//!   file, the Rest contribution fact and every theme label table (or a missing
//!   marker for an extension without one).
//! - `Derive` is pure: `Facts::Fn` reads the fingerprinted inputs,
//!   `Compute::Fn` projects the tables, and every non-fatal finding is recorded
//!   through `Context::Finding`.
//! - `Artifacts` projects the generated Rust table, the generated TypeScript
//!   table and the certificate; `Provenance` stamps the same fields as the
//!   committed certificate; `Encode`/`Decode` persist the typed output for the
//!   machine's cache.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: the Rest contribution fact is an upstream
//!   fact table, not a derivation domain in this machine.
//! - `Machine::Emit::<Domain>` is the only write path; `Derive` never writes.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};
use ::AssetTables::{Compute, Facts};

use super::Render;

/// Input of the asset-table domain.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The asset-table derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = ::AssetTables::Model::Output;

	const ID: &'static str = "Maintain.AssetTables";

	const VERSION: &'static str = "asset-tables/2";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Out = Fingerprint::New();

		Out.Text(Self::ID);

		Out.Text(Self::VERSION);

		for Row in Hosted::MIME::FromExtension::ROWS {
			let (Extension, MediaType) = *Row;

			Out.Text(Extension);

			Out.Text(MediaType);
		}

		Out.Path(&Input.Root.join(Facts::MIME_Path))?;

		// Fingerprint the typed contribution rows, not the whole knowledge
		// store: every other fact table may change without affecting the
		// asset tables.
		let Contribution_Value = Store::Upstream::Contribution::Value(
			&Input.Root.join(Facts::Contribution_Path),
		)
		.map_err(|Why| Error::Input(Self::ID, Why))?;

		Out.Bytes(
			&serde_json::to_vec(&Contribution_Value)
				.map_err(|Why| Error::Input(Self::ID, Why.to_string()))?,
		);

		let Paths = Facts::NLS_Paths(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		for Relative in Paths {
			let File = Input.Root.join(&Relative);

			Out.Text(&Relative);

			match std::fs::read(&File) {
				Ok(Bytes) => {
					Out.Bytes(&Bytes);
				},

				Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
					Out.Text("<missing>");
				},

				Err(Why) => {
					return Err(Error::Input(
						Self::ID,
						format!("{}: {Why}", File.display()),
					));
				},
			}
		}

		// Declared asset files (icon art, theme files, codicon declarations and
		// the gallery product) are fingerprinted through their path, digest,
		// length and presence, and the gallery rows through their values.
		let Assets = Facts::Fn(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		for Asset in &Assets.Assets {
			Out.Text(&Asset.Path);

			Out.Text(&Asset.Kind);

			Out.Text(&Asset.SHA256);

			Out.U64(Asset.Bytes);

			Out.Bool(Asset.Present);
		}

		for Row in &Assets.Gallery {
			Out.Text(&Row.Key);

			Out.Text(&Row.Value);
		}

		Ok(Out)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Facts =
			Facts::Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Computed =
			Compute::Fn(&Facts).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Computed.Findings {
			Context.Finding(
				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},
				Each.Code.as_str(),
				Each.Message.as_str(),
				Each.Subject.as_deref(),
			);
		}

		Ok(Computed)
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Render::Stamp_Provenance(Input, Output, Certificate);
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}

/// Derive the asset tables through the shared catalog machine without writing
/// artifacts.
pub fn Derive(
	Root: &Path,
) -> Result<Hosted::Derivation::Outcome<::AssetTables::Model::Output>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<Domain>(&Input::New(Root))
}

/// Derive and write changed artifacts write-if-changed through the shared
/// catalog machine.
pub fn Emit(
	Root: &Path,
) -> Result<Hosted::Derivation::Emission<::AssetTables::Model::Output>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
