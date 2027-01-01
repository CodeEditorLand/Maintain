//! # Derivation::RestFacts: Rest fact-tree freshness as a shared typed domain
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root holding the typed
//!   `Store::Upstream::FactSnapshot` row in `Target/Knowledge.redb` and the
//!   pinned upstream source.
//! - `Output { Fresh, Tables, Rows, Files, Problems }`: the read-only freshness
//!   report from `Facts::Check::Fn(Root, false)`, so a consumer can key on
//!   whether the facts it reads are current.
//! - `Fingerprint` hashes the canonical fact snapshot value and the canonical
//!   redb table digests of the store-backed scanned facts: any regenerated
//!   side-pass table or store fact changes the derivation key.
//! - `Derive` never writes; the auto-regeneration happens before the key in
//!   `Facts::Prelude` (or through `Facts::Ensure::Auto` at the caller).
//!
//! ## Limits
//!
//! - It verifies the manifest/table/input/upstream digests and the shallow
//!   row-bearing tables (services, commands, channels, conditions, proxies);
//!   the large `schemas` table is only row-checked by the deep validator.
//! - A missing manifest is an `Input` error naming the regeneration
//!   instruction; run `Maintain Facts` (or a machine with `Facts::Prelude`)
//!   first.

use std::path::PathBuf;

use Hosted::Derivation::{
	Artifact,
	Certificate,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
	Severity,
};

/// Typed input of the RestFacts derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	pub Root: PathBuf,
}

/// Typed in-memory output of the RestFacts derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Fresh: bool,

	pub Tables: usize,

	pub Rows: usize,

	pub Files: usize,

	pub Problems: Vec<String>,
}

/// The RestFacts domain registered with `Hosted::Derivation`.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = "Maintain.RestFacts";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		let Store =
			Input.Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Snapshot = Store::Upstream::FactSnapshot::Read_Manifest(&Store)
			.map_err(|Why| {
				Error::Input(
					Self::ID,
					format!(
						"{Why} (regenerate: {})",
						::Generator::Fact::Regen_Instruction()
					),
				)
			})?;

		let Snapshot_Text =
			serde_json::to_string(&Snapshot).map_err(|Why| {
				Error::Input(Self::ID, format!("fact snapshot value: {Why}"))
			})?;

		Fp.Text("Manifest");

		Fp.Text(&Snapshot_Text);

		let Store_Snapshot = Store::Foundation::Family::Snapshot::Fn(&Store)
			.map_err(|Why| {
				Error::Input(
					Self::ID,
					format!(
						"store snapshot: {Why} (regenerate: {})",
						::Generator::Fact::Regen_Instruction()
					),
				)
			})?;

		for Name in [
			"Service",
			"Consumer",
			"Channel",
			"Schema",
			"Proxy",
			"Condition",
			"Command",
			"Keybinding",
			"ExtensionPoint",
			"Menu",
			"StateFamily",
			"Event",
			"Surface",
			"Mined",
		] {
			let Digest = Store_Snapshot.Digest(Name).map_err(|Why| {
				Error::Input(
					Self::ID,
					format!(
						"store table {Name}: {Why} (regenerate: {})",
						::Generator::Fact::Regen_Instruction()
					),
				)
			})?;

			Fp.Text(Name);

			Fp.Text(&Digest);
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Report = ::Facts::Check::Fn(&Input.Root, false);

		Ok(Output {
			Fresh: Report.Fresh,
			Tables: Report.Tables,
			Rows: Report.Rows,
			Files: Report.Files,
			Problems: Report
				.Problems
				.iter()
				.map(|Each| format!("[{}] {}", Each.Code, Each.Detail))
				.collect(),
		})
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Certificate,
	) {
		Certificate.Generator = String::from("Maintain.RestFacts");

		Certificate.Regen = ::Generator::Fact::Regen_Instruction();

		// Closed certificate policy vocabulary: this domain emits no artifact,
		// so it is directive-only (the previous custom spelling failed
		// `Hosted::Certificate::Verify`).
		Certificate.Policy = String::from("DirectiveOnly");

		Certificate.Metadata.insert(
			String::from("Fresh"),
			serde_json::Value::Bool(Output.Fresh),
		);

		Certificate
			.Metadata
			.insert(String::from("Tables"), serde_json::json!(Output.Tables));

		Certificate
			.Metadata
			.insert(String::from("Rows"), serde_json::json!(Output.Rows));

		Certificate
			.Metadata
			.insert(String::from("Files"), serde_json::json!(Output.Files));

		for Problem in &Output.Problems {
			Certificate.Findings.push(Hosted::Derivation::Finding::New(
				Self::ID,
				Severity::Error,
				"facts-stale",
				Problem.clone(),
				None,
			));
		}
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(
		_Input: &Self::Input,

		_Output: &Self::Output,
	) -> Vec<Artifact> {
		Vec::new()
	}
}
