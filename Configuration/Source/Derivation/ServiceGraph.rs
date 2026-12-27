//! # Derivation::ServiceGraph: the static service graph as a shared typed domain
//!
//! ## Contract
//!
//! - `Input` is `ServiceGraph::Derive::Input { Root, Options }`; `Output` is
//!   the existing typed `ServiceGraph::Result::Struct` (findings, summary,
//!   graph, analysis, bag and Tauri state).
//! - `Fingerprint` records the root, every option and a conservative digest of
//!   every source tree/file the analysis reads: the default editor, Sky, Wind
//!   and Mountain source trees, the Rest facts directory, the bag declaration,
//!   the accessor source and any option overrides. Every file's relative path
//!   and bytes are folded in sorted order.
//! - `Derive` calls `ServiceGraph::Derive::Fn` only; no file is written.
//! - `Derive` records every typed finding through `Context::Finding` (error ->
//!   `Error`, warning -> `Warning`, anything else -> `Note`) so
//!   `Outcome.Findings` and the certificate carry the same diagnostics.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator,
//!   regeneration command, `DirectiveOnly` policy (no emitted artifact), the
//!   `Findings` invariant (`Ok` when no error finding remains) and the typed
//!   `Summary`/counts/options in `Metadata`.
//! - `Encode`/`Decode` persist the complete typed `Result::Struct` as compact
//!   JSON; every reachable graph/analysis/bag/Tauri row derives
//!   `Serialize`/`Deserialize`, so a persistent hit restores the same value and
//!   certificate without re-running the analysis. Malformed bytes are a cache
//!   miss (`None`), never a failure. No `VERSION` bump: the typed output and
//!   key are unchanged; only the optional cache codec is new.
//!
//! ## Limits
//!
//! - Tree digesting reads every file on every lookup; this is the price of
//!   correct invalidation for an analysis whose inputs are whole source trees.
//!   A persistent hit skips the analysis but still fingerprints the trees.
//! - Option override paths outside the default trees are digested as files or
//!   directories when they exist.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

pub use crate::ServiceGraph::Derive::Input;

/// The ServiceGraph domain registered with `Hosted::Derivation`.
pub struct Domain;

fn Fingerprint_File(
	Fp:&mut Fingerprint,
	Root:&Path,
	Path:&Path,
) -> Result<(), Error> {
	let Relative = Path
		.strip_prefix(Root)
		.map(|Each| Each.to_string_lossy().into_owned())
		.unwrap_or_else(|_| Path.to_string_lossy().into_owned());

	Fp.Text(&Relative);
	Fp.Path(Path)?;

	Ok(())
}

fn Fingerprint_Path(
	Fp:&mut Fingerprint,
	Root:&Path,
	Path:&Path,
) -> Result<(), Error> {
	if Path.is_file() {
		return Fingerprint_File(Fp, Root, Path);
	}

	if !Path.is_dir() {
		Fp.Text("missing");
		Fp.Text(&Path.to_string_lossy());

		return Ok(());
	}

	for Each in Hosted::Walk::FilesAny::Fn(Path, &[]) {
		Fingerprint_File(Fp, Root, &Each)?;
	}

	Ok(())
}

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = crate::ServiceGraph::Result::Struct;

	const ID:&'static str = "Maintain.ServiceGraph";

	const VERSION:&'static str = "1";

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let Root = &Input.Root;
		let Options = &Input.Options;

		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);
		Fp.Text(Self::VERSION);
		Fp.Text(&Root.to_string_lossy());
		Fp.Bool(Options.Witness);
		Fp.Bool(Options.IncludeUnknown);

		for Each in [
			&Options.EditorSource,
			&Options.BagDeclaration,
			&Options.AccessorSource,
			&Options.MountainSource,
		] {
			match Each {
				Some(Text) => {
					Fp.Text("some");
					Fp.Text(Text);
				},

				None => {
					Fp.Text("none");
				},
			}
		}

		match &Options.ReaderDirectories {
			Some(Directories) => {
				Fp.Text("some");
				Fp.Usize(Directories.len());

				for Each in Directories {
					Fp.Text(Each);
				}
			},

			None => {
				Fp.Text("none");
			},
		}

		for Relative in [
			"Dependency/Microsoft/Dependency/Editor/src",
			"Element/Sky/Source",
			"Element/Wind/Source",
			"Element/Mountain/Configuration/Source",
			"Element/Rest/Generated/Fact",
		] {
			Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
		}

		if let Some(Relative) = &Options.EditorSource {
			Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
		}

		if let Some(Relative) = &Options.BagDeclaration {
			Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
		}

		if let Some(Relative) = &Options.AccessorSource {
			Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
		}

		if let Some(Relative) = &Options.MountainSource {
			Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
		}

		if let Some(Directories) = &Options.ReaderDirectories {
			for Relative in Directories {
				Fingerprint_Path(&mut Fp, Root, &Root.join(Relative))?;
			}
		}

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,
		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output = crate::ServiceGraph::Derive::Fn(Input)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Output.Findings {
			let Severity = match Each.severity.as_str() {
				"error" => Hosted::Derivation::Severity::Error,

				"warning" => Hosted::Derivation::Severity::Warning,

				_ => Hosted::Derivation::Severity::Note,
			};

			Context.Finding(Severity, &Each.id, &Each.message, None);
		}

		Ok(Output)
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		Input:&Self::Input,
		Output:&Self::Output,
		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		use Hosted::Certificate::Invariant;

		Certificate.Generator = String::from("Maintain ServiceGraph");

		Certificate.Regen =
			String::from("cargo run -q -p Maintain -- ServiceGraph");

		Certificate.Policy = String::from("DirectiveOnly");

		let Errors = Output
			.Findings
			.iter()
			.filter(|Each| Each.severity == "error")
			.count();

		let Warnings = Output
			.Findings
			.iter()
			.filter(|Each| Each.severity == "warning")
			.count();

		Certificate.Invariants = vec![Invariant {
			Id:String::from("Findings"),

			Ok:Errors == 0,

			Detail:format!(
				"errors={Errors} warnings={Warnings} total={}",
				Output.Findings.len()
			),
		}];

		let mut Metadata = std::collections::BTreeMap::new();

		Metadata.insert(
			String::from("Summary"),
			serde_json::to_value(&Output.Summary)
				.unwrap_or(serde_json::Value::Null),
		);

		Metadata.insert(String::from("Errors"), serde_json::json!(Errors));

		Metadata.insert(String::from("Warnings"), serde_json::json!(Warnings));

		Metadata.insert(
			String::from("Findings"),
			serde_json::json!(Output.Findings.len()),
		);

		Metadata.insert(
			String::from("Witness"),
			serde_json::Value::Bool(Input.Options.Witness),
		);

		Metadata.insert(
			String::from("IncludeUnknown"),
			serde_json::Value::Bool(Input.Options.IncludeUnknown),
		);

		Certificate.Metadata = Metadata;
	}
}
