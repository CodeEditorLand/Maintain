//! # Derivation::ServiceGraph: the static service graph as a shared typed domain
//!
//! ## Contract
//!
//! - `Input` is `ServiceGraph::Derive::Input { Root, Options }`; `Output` is
//!   the existing typed `ServiceGraph::Result::ServiceGraphResultRow` (findings, summary,
//!   graph, analysis, bag and Tauri state).
//! - `Fingerprint` records the root, every option and a conservative digest of
//!   every source tree/file the analysis reads: the default editor, Sky, Wind
//!   and Mountain source trees, the remaining Rest side-pass facts directory,
//!   the store-backed `Service` and `Consumer` table digests, the bag
//!   declaration, the accessor source and any option overrides. Every file's
//!   relative path and bytes are folded in sorted order.
//! - `Derive` calls `ServiceGraph::Derive::Fn` only; no file is written.
//! - `Derive` records every typed finding through `Context::Finding` (error ->
//!   `Error`, warning -> `Warning`, anything else -> `Note`) so
//!   `Outcome.Findings` and the certificate carry the same diagnostics.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator,
//!   regeneration command, `DirectiveOnly` policy (no emitted artifact), the
//!   `Findings` invariant (`Ok` when no error finding remains) and the typed
//!   `Summary`/counts/options in `Metadata`.
//! - `Encode`/`Decode` persist the complete typed `Result::ServiceGraphResultRow` as compact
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

use bbtree::unsync::BBTreeMap;

use Hosted::Derivation::{
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

use ::ServiceGraph::Derive::Input;

/// The ServiceGraph domain registered with `Hosted::Derivation`.
pub struct Domain;

fn Fingerprint_File(
	Parts:&mut Vec<Hosted::Derivation::Incremental::Part>,

	Root:&Path,

	Path:&Path,
) {

	Parts.push(Hosted::Derivation::Incremental::Part::Labeled(
		Path.strip_prefix(Root)
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_else(|_| Path.to_string_lossy().into_owned()),

		Path.to_path_buf(),
	));
}

fn Fingerprint_Path(
	Parts:&mut Vec<Hosted::Derivation::Incremental::Part>,

	Root:&Path,

	Path:&Path,
) {

	use Hosted::Derivation::Incremental::Part;

	if Path.is_file() {
		return Fingerprint_File(Parts, Root, Path);
	}

	if !Path.is_dir() {
		Parts.push(Part::Text("missing"));

		Parts.push(Part::Text(&Path.to_string_lossy()));

		return;
	}

	for Each in Hosted::Walk::FilesAny::Fn(Path, &[]) {
		Fingerprint_File(Parts, Root, &Each);
	}
}

impl DerivationDomain for Domain {

	type Input = Input;

	type Output = ::ServiceGraph::Result::ServiceGraphResultRow;

	const ID:&'static str = "Maintain.ServiceGraph";

	const VERSION:&'static str = "1";

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Root = &Input.Root;

		let Options = &Input.Options;

		let mut Parts:Vec<Part> = Vec::new();

		Parts.push(Part::Text(Self::ID));

		Parts.push(Part::Text(Self::VERSION));

		Parts.push(Part::Text(&Root.to_string_lossy()));

		Parts.push(Part::Bool(Options.Witness));

		Parts.push(Part::Bool(Options.IncludeUnknown));

		for Each in [
			&Options.EditorSource,

			&Options.BagDeclaration,

			&Options.AccessorSource,

			&Options.MountainSource,
		] {
			match Each {
				Some(Text) => {
					Parts.push(Part::Text("some"));

					Parts.push(Part::Text(Text));
				},

				None => {
					Parts.push(Part::Text("none"));
				},
			}
		}

		match &Options.ReaderDirectories {
			Some(Directories) => {
				Parts.push(Part::Text("some"));

				Parts.push(Part::Usize(Directories.len()));

				for Each in Directories {
					Parts.push(Part::Text(Each));
				}
			},

			None => {
				Parts.push(Part::Text("none"));
			},
		}

		for Relative in [
			"Dependency/Microsoft/Dependency/Editor/src",

			"Element/Sky/Source",

			"Element/Wind/Source",

			"Element/Mountain/Configuration/Source",

			"Element/Rest/Generated/Fact",
		] {
			Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
		}

		let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Store_Snapshot = Store::Foundation::Family::Snapshot::Fn(&Store)
			.map_err(|Cause| {
				Error::Fn(Self::ID, format!("store snapshot: {Cause}"))
			})?;

		for (Table, Family) in
			[("services", "Service"), ("consumers", "Consumer")]
		{
			let Digest = Store_Snapshot.Digest(Family).map_err(|Cause| {
				Error::Fn(Self::ID, format!("store table {Table}: {Cause}"))
			})?;

			Parts.push(Part::Text(Table));

			Parts.push(Part::Text(&Digest));
		}

		if let Some(Relative) = &Options.EditorSource {
			Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
		}

		if let Some(Relative) = &Options.BagDeclaration {
			Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
		}

		if let Some(Relative) = &Options.AccessorSource {
			Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
		}

		if let Some(Relative) = &Options.MountainSource {
			Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
		}

		if let Some(Directories) = &Options.ReaderDirectories {
			for Relative in Directories {
				Fingerprint_Path(&mut Parts, Root, &Root.join(Relative));
			}
		}

		// Cache addressing distinguishes every option; the key itself is the
		// same ordered raw-byte fingerprint as the previous `Fp.Text`/
		// `Fp.Path`/`Fp.Bool`/`Fp.Usize` construction.
		let Descriptor = format!(
			"{}|witness={}|unknown={}|editor={:?}|bag={:?}|accessor={:?}|\
			 mountain={:?}|readers={:?}",
			Root.to_string_lossy(),

			Options.Witness,

			Options.IncludeUnknown,

			Options.EditorSource,

			Options.BagDeclaration,

			Options.AccessorSource,

			Options.MountainSource,

			Options.ReaderDirectories
		);

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,

			Self::VERSION,

			&Descriptor,

			&Parts,
		)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output = ::ServiceGraph::Derive::Fn(Input)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Output.Findings {
			Context.Finding(
				match Each.severity.as_str() {
					"error" => Hosted::Derivation::Severity::Error,

					"warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},

				&Each.id,

				&Each.message,

				None,
			);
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
			ID:String::from("Findings"),

			Ok:Errors == 0,

			Detail:format!(
				"errors={Errors} warnings={Warnings} total={}",

				Output.Findings.len()
			),
		}];

		let mut Metadata = BBTreeMap::new();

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
