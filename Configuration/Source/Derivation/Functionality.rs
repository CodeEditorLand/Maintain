//! # Derivation::Functionality: FunctionalityRegistry rows and typed projections (in-memory)
//!
//! ## Contract
//!
//! - `Rows() -> Result<Vec<Functionality>, String>` validates
//!   `Maintain::Functionality::Catalog/Validate` and returns every canonical
//!   `Carrier::Functionality` Container row in ID order; no derived Store kind
//!   and no Store::Derived publication exist.
//! - `Domain` implements `Hosted::Derivation::Domain` id `Maintain.Functionality`
//!   version `functionality/1`: `Fingerprint` keys on the deterministic rendered
//!   projection digest, `Derive` returns the typed `Output { Rows, Digest,
//!   Rust_Text, TS_Text }`, `Artifacts` emits the generated Rust/TypeScript
//!   projections from the same in-memory rows (`Projection::Render_Rust` via
//!   `quote!` + `Hosted::Code::Pretty`, `Projection::Render_Ts` via the shared
//!   `Generator::Projection` emitter), and `Provenance` stamps the canonical
//!   `Land.Certificate/1` fields.
//!
//! ## Limits
//!
//! - Projection only; catalog/validation/measurement stay in
//!   `Maintain::Functionality` and the row algebra in
//!   `Carrier::FunctionalityModel`.

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.Functionality";

/// Derivation version; bump when rows or projections can change.
pub const Domain_Version: &str = "functionality/1";

/// Exact catalog command that regenerates the rows and projections.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Functionality";

/// Generated Rust projection path relative to the Land root.
pub const Rust_Relative: &str =
	"Element/Maintain/Configuration/Generated/FunctionalityRegistry.rs";

/// Generated TypeScript projection path relative to the Land root.
pub const TS_Relative: &str =
	"Element/Maintain/Configuration/Generated/FunctionalityRegistry.ts";

/// Typed input of the Functionality derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

/// Typed output of the Functionality derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
	/// Canonical Functionality rows in ID order.
	pub Rows: Vec<Functionality>,

	/// Canonical digest of the rendered projections.
	pub Digest: String,

	/// Rendered generated Rust projection text.
	pub Rust_Text: String,

	/// Rendered generated TypeScript projection text.
	pub TS_Text: String,
}

impl Output {
	/// Build one output from canonical rows, rendering both projections and
	/// digesting their deterministic text.
	pub fn New(Functions: Vec<Functionality>) -> Result<Self, String> {
		let Rust_Text = Projection::Render_Rust(&Functions)?;

		let TS_Text = Projection::Render_Ts(&Functions)?;

		let Digest =
			Hosted::Digest::Text::Fn(&format!("{Rust_Text}\n{TS_Text}"));

		Ok(Output { Rows: Functions, Digest, Rust_Text, TS_Text })
	}
}

/// The Functionality derivation domain registered with `Hosted::Derivation`.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(
		_Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		let Functions = Rows()
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let Outcome = Output::New(Functions)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let mut Fp = Hosted::Derivation::Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Outcome.Digest);

		Ok(Fp)
	}

	fn Derive(
		_Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		let Functions = Rows()
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		Output::New(Functions)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator = String::from("Maintain Functionality");

		Certificate.Regen = Regen_Command.to_string();

		Certificate.Policy = String::from("Mixed");

		Certificate
			.Metadata
			.insert(String::from("Rows"), serde_json::json!(Output.Rows.len()));

		Certificate
			.Metadata
			.insert(String::from("Digest"), serde_json::json!(Output.Digest));
	}

	fn Encode(_Output: &Self::Output) -> Option<Vec<u8>> { None }

	fn Decode(_Bytes: &[u8]) -> Option<Self::Output> { None }

	fn Artifacts(
		_Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		vec![
			Hosted::Derivation::Artifact::New(
				Rust_Relative,
				Output.Rust_Text.clone(),
			),
			Hosted::Derivation::Artifact::New(
				TS_Relative,
				Output.TS_Text.clone(),
			),
		]
	}
}

/// Builds the canonical in-memory `Functionality` rows in ID order.
pub fn Rows() -> Result<Vec<Functionality>, String> {
	let Catalog = crate::Functionality::Catalog()?;

	crate::Functionality::Validate()?;

	Ok(Catalog.Rows().into_iter().cloned().collect())
}

pub mod Projection;

use std::path::PathBuf;

use ::Common::Notice::Functionality;
