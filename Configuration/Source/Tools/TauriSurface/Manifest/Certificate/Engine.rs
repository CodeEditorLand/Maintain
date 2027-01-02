//! # Tools::TauriSurface::Manifest::Certificate::Engine: build the fresh engine certificate for one rendered surface.
//!
//! ## Contract
//!
//! - `Fn`: Build the fresh engine certificate for one rendered surface.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Build the fresh engine certificate for one rendered surface.
pub(in crate::Tools::TauriSurface) fn Fn(
	Root: &std::path::Path,

	Outputs: &[(String, String)],

	Manifest: &SurfaceManifest,
) -> Result<Hosted::Derivation::Certificate, String> {
	let Key = crate::Tools::Derive::TauriSurface_Key(Root)
		.map_err(|Why| format!("certificate key: {Why}"))?;

	let Inputs = Input_Rows(Root)?;

	let Outputs = Outputs
		.iter()
		.map(|(Path, Text)| {
			Hosted::Certificate::DigestRow::From_Text(Path, Text)
				.With_Policy("CheckedIn")
		})
		.collect::<Vec<_>>();

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(String::from("Land.TauriSurface/1")),
	);

	Metadata.insert(
		String::from("Surface"),
		serde_json::to_value(Manifest).unwrap_or(serde_json::Value::Null),
	);

	let Generator = Certificate_Generator();

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Hosted::Provenance::Emit::Attach(&Generator, &mut Certificate);

	Certificate.Inputs = Inputs;

	Certificate.Outputs = Outputs;

	Certificate.Metadata = Metadata;

	Ok(Certificate)
}

use bbtree::unsync::BBTreeMap;

use crate::Tools::TauriSurface::Manifest::Certificate::Generator::Fn as Certificate_Generator;
use crate::Tools::TauriSurface::Manifest::Input::Rows::Fn as Input_Rows;
use crate::Tools::TauriSurface::Manifest::Row::SurfaceManifest::Struct as SurfaceManifest;
