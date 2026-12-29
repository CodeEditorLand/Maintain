//! # Derivation::DTO: the one DTO/contract codec projection as a shared typed domain
//!
//! ## Contract
//!
//! - `Input::New(Root)`: the Land root holding the Rust DTO sources named by
//!   the typed Common DTO family table and the typed Mountain DTO
//!   classification tables, plus the typed cross-language contract schema
//!   (`Contract/Facts.rs`) and its pinned authoritative sources.
//! - `Output`: the rendered Sky `.d.ts` declarations and Mountain `.rs` alias
//!   modules, the cross-language TypeScript codec modules (the shared runtime
//!   module, the compact codec runtime module, one module per contract family
//!   and the compatibility barrel), Rust DTO module and contract module index
//!   (final, provenance-stamped bytes) plus the canonical `Land.Certificate/1`
//!   text for the derivation.
//!   The separate
//!   `Maintain.Contract.CrossLanguage` domain/certificate is retired: the DTO
//!   domain is the one owner of DTO and contract codecs and its certificate is
//!   the one checked-in certificate (`DTO/Certificate.json`).
//! - `Fingerprint` folds the canonical domain identity and every direct input
//!   file: the typed DTO manifest owner sources, every family's declared
//!   `Source` file and every file below the sibling `<stem>/` module directory
//!   the `syn` walk can reach, the `Contract/**` typed schema/renderer sources,
//!   the `Contract::Facts::Inputs` and `Contract::Families::Definition::Inputs`
//!   pinned upstream/Rust/Mountain sources. Absolute roots never enter the key.
//! - Every family declaration/alias artifact and every cross-language contract
//!   artifact probes the shared `Hosted::Stage::Cache` through
//!   `Generator::Codegen::Engine::Emit::Skip::Begin` with the canonical family
//!   or contract material, renderer identity and producer before rendering: a
//!   hit whose existing output still has its recorded SHA-256 reads the existing
//!   artifact bytes (the same final bytes the renderer and `Eliminated::Fn`
//!   produced) and skips rendering, forming and the tsrs gate; a miss renders
//!   and forms as before, runs the one tsrs gate on `.ts`, and records the
//!   pre-render marker only when `Input.Record` is true (a real `Machine::Emit`
//!   path, never a check or dry run).
//! - `Derive` is read-only: it calls the single `Derive::DTO` implementation
//!   (`Derive::DTO::Derive::Surface::Fn`), renders each family through
//!   `Codegen::Generator::DTO::RenderTs` / `RenderRust`, and forms each
//!   artifact through `Generator::Codegen::Output::Eliminated::Fn` so the bytes carry the
//!   same banner, inline pass and TypeScript gate as the legacy write path. It
//!   then calls `Contract::Derive::Fn(Root)` (typed schema validation + drift
//!   pins; any error problem refuses the derive) and renders the cross-language
//!   TS/Rust modules plus the contract module index through
//!   `Contract::Render::{TypeScript_Runtime, TypeScript_Shared,
//!   TypeScript_Family, TypeScript, Rust, Module}`; the contract invariants are
//!   attached to the one DTO certificate.
//! - `Artifacts` maps every rendered family output plus the certificate under
//!   `Element/Sky/Source/Generated/DTO/Certificate.json`, the cross-language
//!   shared TypeScript module, the compact codec runtime module, the per-family
//!   TypeScript modules, the compatibility barrel, the Rust DTO module and the
//!   contract module index;
//!   `Machine::Emit` owns the write-if-changed step and `Machine::Check` the
//!   read-only freshness comparison. The redb
//!   `Derived::Kind::CrossLanguage` rows are published by
//!   `Contract::Derived::Publish(Root)` at the DTO emit boundary.
//! - `Provenance` attaches the rendered certificate fields to the engine
//!   certificate, so `Outcome.Certificate` and the checked-in certificate are
//!   one document.
//! - `Encode`/`Decode` round-trip the typed output for the optional persistent
//!   cache; a cache hit never re-parses or re-renders.
//!
//! ## Limits
//!
//! - `Fingerprint` over-approximates inputs by hashing the whole family module
//!   directory rather than only the files the walk visited; an unrelated edit
//!   below that directory changes the key (a cache miss, never stale bytes).
//! - Bump `Domain_Version` when a renderer, the serde-name rules, the
//!   Eliminated form stage or the folded contract schema/renderer can change
//!   the emitted bytes; the engine key only sees inputs and this version.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

/// Stable domain id, also the generation-ledger generator id.
pub const Domain_ID:&str = "Maintain.Codegen.DTO";

/// Semantic version recorded in the certificate; bump when output can change.
pub const Domain_Version:&str = "dto/7";

/// Producer stamped into the generated banners and the certificate.
pub const Producer:&str =
	crate::Generator::DTO::Constants::Producer::Const;

/// Exact regeneration command recorded in the certificate.
pub const Regen:&str = "cargo run -q -p Maintain -- Codegen DTO";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Producer,
		Domain_Version,
		Domain_ID,
		Regen,
	)
}

/// Typed DTO manifest module declaration, repository-relative.
pub const Manifest_Source_Root:&str =
	"Element/Maintain/Derive/Source/DTO/Manifest.rs";

/// Typed DTO manifest owner directory, repository-relative.
pub const Manifest_Source_Directory:&str =
	"Element/Maintain/Derive/Source/DTO/Manifest";

/// Folded cross-language contract schema/renderer directory,
/// repository-relative.
pub const Contract_Source_Directory:&str =
	"Element/Maintain/Codegen/Source/Contract";

/// Folded cross-language contract module declaration, repository-relative.
pub const Contract_Source_Root:&str =
	"Element/Maintain/Codegen/Source/Contract.rs";

/// Checked-in derivation certificate, repository-relative.
pub const Certificate_Path:&str =
	"Element/Sky/Source/Generated/DTO/Certificate.json";

/// Typed input of the DTO projection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
	pub Root:PathBuf,

	/// Whether a real emit may record pre-render skip markers; a check or dry
	/// run keeps this false so it never writes cache state.
	pub Record:bool,
}

impl Input {
	pub fn New(Root:impl Into<PathBuf>) -> Self {
		Input { Root:Root.into(), Record:false }
	}

	/// Mark this input as a real emit that may record pre-render markers.
	pub fn With_Record(mut self, Record:bool) -> Self {
		self.Record = Record;

		self
	}
}

/// One rendered, provenance-stamped artifact with its repository-relative
/// path.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rendered {
	pub Relative:String,

	pub Text:String,
}

/// Typed in-memory output of the DTO derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Number of Common DTO families rendered.
	pub Families:usize,

	/// Number of derived DTO items across every family.
	pub Items:usize,

	/// Number of authored cross-language contract types.
	#[serde(default)]
	pub Contract_Types:usize,

	/// Number of cross-language contracts in the folded schema.
	#[serde(default)]
	pub Contract_Contracts:usize,

	/// Number of passing cross-language schema/pin checks.
	#[serde(default)]
	pub Contract_Checks:usize,

	/// Sky declarations, Mountain alias modules and the cross-language TS/Rust
	/// modules in deterministic path order.
	pub Artifacts:Vec<Rendered>,

	/// Canonical `Land.Certificate/1` document for this derivation.
	pub Certificate:String,
}

/// The DTO projection domain registered with `Hosted::Derivation`.
pub struct Domain;

/// Every direct input file, repository-relative and sorted.
fn Input_Files(Root:&Path) -> Result<Vec<String>, String> {
	let Manifest = ::Derive::DTO::Derive::Read::Read_Families::Fn(Root)?;

	let mut Files:BTreeSet<String> = BTreeSet::new();

	Files.insert(String::from(Manifest_Source_Root));

	Collect_Dir(Root, Manifest_Source_Directory, &mut Files)?;

	for Family in &Manifest.Families {
		Files.insert(Family.Source.to_string());

		Collect_Dir(
			Root,
			Family.Source.strip_suffix(".rs").unwrap_or(Family.Source),
			&mut Files,
		)?;
	}

	Files.insert(String::from(Contract_Source_Root));

	Collect_Dir(Root, Contract_Source_Directory, &mut Files)?;

	for &Relative in crate::Contract::Facts::Inputs {
		Files.insert(Relative.to_string());
	}

	for &Relative in crate::Contract::Families::Definition::Inputs {
		Files.insert(Relative.to_string());
	}

	Ok(Files.into_iter().collect())
}

/// Collect every file below `Relative` (sorted by entry name) into `Files`.
fn Collect_Dir(
	Root:&Path,

	Relative:&str,

	Files:&mut BTreeSet<String>,
) -> Result<(), String> {
	let Dir = Root.join(Relative);

	if !Dir.is_dir() {
		return Ok(());
	}

	let Read =
		std::fs::read_dir(&Dir).map_err(|Why| format!("{Relative}: {Why}"))?;

	let mut Entries:Vec<std::fs::DirEntry> = Vec::new();

	for Each in Read {
		Entries.push(Each.map_err(|Why| format!("{Relative}: {Why}"))?);
	}

	Entries.sort_by_key(|Each| Each.file_name());

	for Entry in Entries {
		let Name = Entry.file_name().to_string_lossy().to_string();

		let Child = format!("{Relative}/{Name}");

		let Path = Entry.path();

		if Path.is_dir() {
			Collect_Dir(Root, &Child, Files)?;
		} else if Path.is_file() {
			Files.insert(Child);
		}
	}

	Ok(())
}

/// Fill the canonical provenance fields shared by the engine certificate and
/// the checked-in certificate text.
fn Stamp(
	Root:&Path,

	Families:usize,

	Items:usize,

	Contract:&crate::Contract::Model::Output,

	Artifacts:&[Rendered],

	Certificate:&mut Hosted::Derivation::Certificate,
) -> Result<(), String> {
	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = Input_Files(Root)?
		.iter()
		.map(|Relative| DigestRow::From_File(Root, Relative))
		.collect::<Result<Vec<_>, String>>()?;

	Certificate.Outputs = Artifacts
		.iter()
		.map(|Each| {
			DigestRow::From_Text(&Each.Relative, &Each.Text)
				.With_Policy("CheckedIn")
		})
		.collect();

	let Contract_Families = Contract
		.Types
		.iter()
		.map(|Each| Each.Contract.as_str())
		.collect::<BTreeSet<_>>()
		.len();

	Certificate.Invariants = vec![
		Invariant {
			ID:String::from("Families"),

			Ok:Families > 0,

			Detail:format!("{Families} Common DTO families"),
		},
		Invariant {
			ID:String::from("Items"),

			Ok:Items > 0,

			Detail:format!("{Items} derived DTO items"),
		},
		Invariant {
			ID:String::from("Artifacts"),

			Ok:Artifacts.len() == Families * 2 + Contract_Families + 5,

			Detail:format!(
				"{} rendered artifacts for {Families} families plus \
				 {Contract_Families} cross-language family modules, the shared \
				 module, compact codec runtime module, compatibility barrel, Rust \
				 module and contract module index",
				Artifacts.len()
			),
		},
	];

	Certificate
		.Invariants
		.extend(crate::Contract::Render::Invariants(Contract));

	Certificate
		.Metadata
		.insert("Families".to_string(), serde_json::json!(Families));

	Certificate.Metadata.insert("Items".to_string(), serde_json::json!(Items));

	Certificate
		.Metadata
		.insert("Artifacts".to_string(), serde_json::json!(Artifacts.len()));

	let Contract_Names:std::collections::BTreeSet<&str> =
		Contract.Types.iter().map(|Each| Each.Contract.as_str()).collect();

	let Contract_Checks:usize =
		Contract.Checks.iter().filter(|Each| Each.Level == "pass").count();

	Certificate.Metadata.insert(
		"ContractTypes".to_string(),
		serde_json::json!(Contract.Types.len()),
	);

	Certificate.Metadata.insert(
		"ContractContracts".to_string(),
		serde_json::json!(Contract_Names.len()),
	);

	Certificate.Metadata.insert(
		"ContractChecks".to_string(),
		serde_json::json!(Contract_Checks),
	);

	Certificate.Metadata.insert(
		"ContractErrors".to_string(),
		serde_json::json!(Contract.Problems.len()),
	);

	Ok(())
}

/// Probe one artifact before rendering: a pre-render hit reads the existing
/// verified output bytes, a miss renders, records the pre-render marker when
/// `Record` is true and returns the rendered bytes.
fn Probe_Artifact(
	Root:&Path,

	Relative:&str,

	Record:bool,

	Renderer:&str,

	Material:&str,

	Render:impl FnOnce() -> Result<String, Error>,
) -> Result<Rendered, Error> {
	let At = Root.join(Relative);

	let Text = match ::Generator::Codegen::Engine::Emit::Skip::Begin(
		Root, &At, Producer, Renderer, Material,
	) {
		::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {
			match std::fs::read_to_string(&At) {
				Ok(Existing) => Existing,

				Err(_) => Render()?,
			}
		},

		::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(Ticket) => {
			let Text = Render()?;

			Ticket.Record_Bytes(Record, Text.as_bytes());

			Text
		},
	};

	Ok(Rendered { Relative:Relative.to_string(), Text })
}

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = Domain_ID;

	const VERSION:&'static str = Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Files = Input_Files(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let mut Parts:Vec<Part> = Vec::with_capacity(Files.len() + 3);

		Parts.push(Part::Text(Self::ID));

		Parts.push(Part::Text(Self::VERSION));

		Parts.push(Part::Text(Producer));

		for Relative in &Files {
			Parts.push(Part::Labeled(
				Relative.clone(),
				Input.Root.join(Relative),
			));
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input:&Self::Input,

		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Root = &Input.Root;

		let Project = ::Derive::DTO::Derive::Surface::Fn::Fn(Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let mut Order:Vec<&Family_Model> = Project.Families.iter().collect();

		// Families with no cross-family imports render first so an imported
		// declaration file is gated after its provider exists.
		Order.sort_by_key(|Each| !Each.Imports.is_empty());

		let Items:usize =
			Project.Families.iter().map(|Each| Each.Items.len()).sum();

		let mut Artifacts:Vec<Rendered> = Vec::new();

		let Project_Material =
			::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
				"dto-project",
				std::slice::from_ref(&Project),
			);

		for Family in Order {
			let Family_Material =
				::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
					"dto-family",
					std::slice::from_ref(Family),
				);

			let Rust_Material =
				::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
					&Project_Material,
					&Family_Material,
				]);

			Artifacts.push(Probe_Artifact(
				Root,
				&Family.Outputs.Sky,
				Input.Record,
				"Codegen::Generator::DTO::RenderTs/1",
				&Family_Material,
				|| {
					let Ts_Path = Root.join(&Family.Outputs.Sky);

					let Raw = crate::Generator::DTO::RenderTs::Fn(Family)
						.map_err(|Each| {
							Error::Fn(Domain_ID, Each.to_string())
						})?;

					::Generator::Codegen::Output::Eliminated::Fn::Fn(
						&Ts_Path, &Raw, Producer,
					)
					.map_err(|Each| Error::Fn(Domain_ID, Each.to_string()))
				},
			)?);

			Artifacts.push(Probe_Artifact(
				Root,
				&Family.Outputs.Mountain,
				Input.Record,
				"Codegen::Generator::DTO::RenderRust/1",
				&Rust_Material,
				|| {
					let Rust_Path = Root.join(&Family.Outputs.Mountain);

					let Raw = crate::Generator::DTO::RenderRust::Fn(
						&Project, Family,
					)
					.map_err(|Each| {
						Error::Fn(Domain_ID, Each.to_string())
					})?;

					::Generator::Codegen::Output::Eliminated::Fn::Fn(
						&Rust_Path, &Raw, Producer,
					)
					.map_err(|Each| Error::Fn(Domain_ID, Each.to_string()))
				},
			)?);
		}

		Artifacts.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

		let Contract = crate::Contract::Derive::Fn(Root)
			.map_err(|Why| Error::Fn(Self::ID, format!("contract: {Why}")))?;

		if !Contract.Problems.is_empty() {
			return Err(Error::Fn(
				Self::ID,
				format!("contract: {}", Contract.Problems.join("; ")),
			));
		}

		let Contract_Material =
			::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
				"dto-contract",
				std::slice::from_ref(&Contract),
			);

		Artifacts.push(Probe_Artifact(
			Root,
			crate::Contract::Render::TypeScript_Runtime_Path,
			Input.Record,
			"Codegen::Contract::Render::TypeScriptRuntime/1",
			&Contract_Material,
			|| Ok(crate::Contract::Render::TypeScript_Runtime(&Contract)),
		)?);

		Artifacts.push(Probe_Artifact(
			Root,
			crate::Contract::Render::TypeScript_Shared_Path,
			Input.Record,
			"Codegen::Contract::Render::TypeScriptShared/1",
			&Contract_Material,
			|| Ok(crate::Contract::Render::TypeScript_Shared(&Contract)),
		)?);

		for Family in crate::Contract::Render::Contract_Names(&Contract.Types) {
			let Family_Material =
				::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
					&Contract_Material,
					&Family,
				]);

			Artifacts.push(Probe_Artifact(
				Root,
				&crate::Contract::Render::TypeScript_Path_Of(&Family),
				Input.Record,
				"Codegen::Contract::Render::TypeScriptFamily/1",
				&Family_Material,
				|| {
					Ok(crate::Contract::Render::TypeScript_Family(
						&Contract, &Family,
					))
				},
			)?);
		}

		Artifacts.push(Probe_Artifact(
			Root,
			crate::Contract::Render::TypeScript_Path,
			Input.Record,
			"Codegen::Contract::Render::TypeScript/1",
			&Contract_Material,
			|| Ok(crate::Contract::Render::TypeScript(&Contract)),
		)?);

		Artifacts.push(Probe_Artifact(
			Root,
			crate::Contract::Render::Rust_Path,
			Input.Record,
			"Codegen::Contract::Render::Rust/1",
			&Contract_Material,
			|| Ok(crate::Contract::Render::Rust(&Contract)),
		)?);

		Artifacts.push(Probe_Artifact(
			Root,
			crate::Contract::Render::Module_Path,
			Input.Record,
			"Codegen::Contract::Render::Module/1",
			&Contract_Material,
			|| {
				::Generator::Codegen::Output::Eliminated::Fn::Fn(
					&Root.join(crate::Contract::Render::Module_Path),
					&crate::Contract::Render::Module(),
					Producer,
				)
				.map_err(|Each| Error::Fn(Domain_ID, Each.to_string()))
			},
		)?);

		Artifacts.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

		let Contract_Names:std::collections::BTreeSet<&str> =
			Contract.Types.iter().map(|Each| Each.Contract.as_str()).collect();

		let Contract_Checks:usize =
			Contract.Checks.iter().filter(|Each| Each.Level == "pass").count();

		let Key = Hosted::Derivation::Machine::New()
			.Key_Of::<Domain>(Input)
			.map_err(|Each| Error::Fn(Self::ID, Each.to_string()))?;

		let mut Certificate =
			Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

		Stamp(
			Root,
			Project.Families.len(),
			Items,
			&Contract,
			&Artifacts,
			&mut Certificate,
		)
		.map_err(|Why| Error::Fn(Self::ID, Why))?;

		Ok(Output {
			Families:Project.Families.len(),
			Items,
			Contract_Types:Contract.Types.len(),
			Contract_Contracts:Contract_Names.len(),
			Contract_Checks,
			Artifacts,
			Certificate:Hosted::Provenance::Emit::JSON(&Certificate)
				.map_err(|Why| Error::Fn(Self::ID, Why))?,
		})
	}

	fn Provenance(
		_Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		if let Ok(Parsed) = Hosted::Certificate::Parse(&Output.Certificate) {
			Hosted::Certificate::Attach(Certificate, &Parsed);
		}
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		let mut Rows:Vec<Artifact> = Output
			.Artifacts
			.iter()
			.map(|Each| {
				Artifact::New(
					Input.Root.join(&Each.Relative),
					Each.Text.clone(),
				)
			})
			.collect();

		Rows.push(Artifact::New(
			Input.Root.join(Certificate_Path),
			Output.Certificate.clone(),
		));

		Rows
	}
}

use ::Derive::DTO::Model::Family_Model::Struct as Family_Model;
