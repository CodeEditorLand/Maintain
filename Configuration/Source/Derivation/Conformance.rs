//! # Derivation::Conformance: canonical provenance for the Reactor conformance manifest
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root holding the deterministic conformance
//!   certificate manifest
//!   `Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/
//!   Certificates.json` and the conformance producer/contract sources listed in
//!   `Inputs`.
//! - `Fingerprint` digests every declared input through
//!   `Provenance::Digest::Input` (the manifest as one `File`, the
//!   ReactorConformance `.rs` tree and the Reactor conformance contract as
//!   `Glob` rows); any manifest or conformance-source change changes the key.
//! - `Derive` reads the manifest, validates its shape and conformance
//!   semantics, and returns a typed `Output`. It never writes and never runs a
//!   behavioural suite.
//! - Validation enforces the Reactor conformance rules on the recorded rows:
//!   rows are sorted by raw `(surface, family)` and at most one row exists per
//!   ASCII case-insensitive `(surface, family)` group (duplicate spellings that
//!   differ only in letter case are rejected); `exact` only for a `Behavioural`
//!   certificate with at least one check and every check passed (`failed ==
//!   unsupported == gaps == 0`); `fidelity` is `Exact` only when `exact`;
//!   structural certificates are never `Exact`; `exactSurfaces` equals the
//!   surfaces whose every certificate passed and which have at least one
//!   behavioural certificate; `families`, `counts` and the report
//!   totals/fidelity agree with the certificate rows.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator
//!   `Maintain Conformance`, the catalog regeneration command, `CheckedIn`
//!   policy, the manifest and source digest rows as `Inputs`, invariants and
//!   metadata recording that the evidence is the recorded manifest only.
//! - `Artifacts` emits one canonical certificate beside the manifest:
//!   `Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/
//!   Certificates.certificate.json`. `Outcome.Certificate` and the emitted
//!   certificate are the same document.
//!
//! ## Limits
//!
//! - The manifest is evidence of a compiled conformance report produced by
//!   `Mountain::IPC::ReactorConformance::Report::Export`; this domain attests
//!   its bytes and recorded verdicts. It does not execute the behavioural
//!   suites and cannot prove the recorded results were freshly observed.
//! - Per-suite non-emptiness and the `report.suites` count are not
//!   reconstructible from per-certificate rows; the gated export test
//!   `Test/CertificatesExport.rs` owns that report-level assertion.
//! - Refreshing the manifest still requires the gated conformance test run
//!   (`LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib
//!   --features ReactorBackend ReactorConformance -- IPC::ReactorConformance`);
//!   this domain only re-attests the refreshed bytes.
//! - Changing a conformance source without re-running the suites invalidates
//!   the certificate (its input digest is stale); re-emitting the certificate
//!   then attests the old manifest again until the suites are re-run.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use Hosted::{
	Certificate::{DigestRow, Invariant},
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};

/// Stable derivation domain id.
pub const Domain_ID:&str = "Maintain.Conformance";

/// Derivation version; bump when the validated shape or emitted certificate
/// can change.
pub const Domain_Version:&str = "conformance/1";

/// Producer recorded in the certificate and generation ledger.
pub const Generator:&str = "Maintain Conformance";

/// Exact catalog command that re-emits the canonical certificate.
pub const Regen_Command:&str =
	"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance";

/// Exact gated test command that re-runs the suites and rewrites the
/// deterministic conformance manifest. This domain never runs it.
pub const Manifest_Refresh_Command:&str = "LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance";

/// Committed deterministic conformance certificate manifest, relative to the
/// Land root.
pub const Manifest_Relative:&str = "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.json";

/// Committed canonical `Land.Certificate/1` envelope emitted by this domain,
/// relative to the Land root.
pub const Certificate_Relative:&str = "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json";

/// Manifest schema version understood by this domain.
pub const Manifest_Schema_Version:u32 = 1;

/// Stable producer name recorded inside the manifest.
pub const Manifest_Generator:&str =
	"Mountain::IPC::ReactorConformance::Report::Export";

/// Declared inputs of the derivation: the manifest, every Rust source below the
/// ReactorConformance tree (two glob depths so both top-level and nested suite
/// files are covered regardless of separator matching) and the Reactor
/// conformance contract sources.
pub const Inputs:&[&str] = &[
	Manifest_Relative,
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",
	"Substrate/Reactor/Source/Conformance.rs",
	"Substrate/Reactor/Source/Conformance/*.rs",
];

/// Typed input of the conformance provenance derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root:PathBuf,
}

/// Typed in-memory output: the recorded manifest facts this domain validated.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// SHA-256 of the manifest raw bytes.
	pub Manifest_Digest:String,

	/// Manifest byte length.
	pub Manifest_Bytes:u64,

	/// Recorded manifest schema version.
	pub Schema_Version:u32,

	/// Recorded manifest producer.
	pub Manifest_Generator:String,

	/// Recorded certificate rows.
	pub Certificates:usize,

	/// Recorded rows with `exact == true`.
	pub Exact_Certificates:usize,

	/// Recorded rows with `oracle == "Behavioural"`.
	pub Behavioural_Certificates:usize,

	/// Recorded rows with `oracle == "Structural"`.
	pub Structural_Certificates:usize,

	/// Recorded exact surfaces.
	pub Exact_Surfaces:usize,

	/// Recorded certificate families.
	pub Families:usize,

	/// Recorded suite count in the report summary.
	pub Suites:usize,

	/// Recorded total checks in the report summary.
	pub Checks:usize,

	/// Recorded passing checks in the report summary.
	pub Passed:usize,

	/// Recorded failing checks in the report summary.
	pub Failed:usize,

	/// Recorded unsupported checks in the report summary.
	pub Unsupported:usize,

	/// Recorded gap checks in the report summary.
	pub Gaps:usize,

	/// Recorded `report.exact` value; never a fresh behavioural verdict.
	pub Recorded_Report_Exact:bool,

	/// Recorded `report.fidelity` value.
	pub Recorded_Report_Fidelity:String,

	/// Deterministic consistency problems; empty means the manifest is
	/// internally consistent and obeys the conformance exactness rules.
	pub Problems:Vec<String>,
}

impl Output {
	/// Whether the manifest is internally consistent.
	pub fn Ok(&self) -> bool { self.Problems.is_empty() }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
	Schema_Version:u32,

	Generator:String,

	Report:Report_Summary,

	Counts:Counts,

	Families:Vec<String>,

	Exact_Surfaces:Vec<String>,

	Certificates:Vec<Certificate_Row>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report_Summary {
	Checks:usize,

	Exact:bool,

	Failed:usize,

	Fidelity:String,

	Gaps:usize,

	Passed:usize,

	Suites:usize,

	Unsupported:usize,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Counts {
	Certificates:usize,

	Exact_Certificates:usize,

	Exact_Surfaces:usize,

	Families:usize,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Certificate_Row {
	Checks:usize,

	Exact:bool,

	Failed:usize,

	Family:String,

	Fidelity:String,

	Gaps:usize,

	Oracle:String,

	Passed:usize,

	Suite:String,

	Surface:String,

	Unsupported:usize,
}

fn Digest_Rows(Root:&Path) -> Vec<DigestRow> {
	Inputs
		.iter()
		.map(|Declared| crate::Provenance::Digest::Input(Root, Declared))
		.collect()
}

fn Check_Row(Row:&Certificate_Row) -> (bool, bool) {
	let Expected_Exact = Row.Oracle == "Behavioural"
		&& Row.Checks > 0
		&& Row.Passed == Row.Checks
		&& Row.Failed == 0
		&& Row.Unsupported == 0
		&& Row.Gaps == 0;

	let All_Passed = Row.Checks > 0
		&& Row.Passed == Row.Checks
		&& Row.Failed == 0
		&& Row.Unsupported == 0
		&& Row.Gaps == 0;

	(Expected_Exact, All_Passed)
}

/// Validate every recorded conformance rule; return deterministic problems.
fn Validate_Manifest(Manifest:&Manifest) -> Vec<String> {
	let mut Problems:Vec<String> = Vec::new();

	if Manifest.Schema_Version != Manifest_Schema_Version {
		Problems.push(format!(
			"manifest-schema-version: schemaVersion {} is not {}",
			Manifest.Schema_Version, Manifest_Schema_Version
		));
	}

	if Manifest.Generator != Manifest_Generator {
		Problems.push(format!(
			"manifest-generator: generator `{}` is not `{Manifest_Generator}`",
			Manifest.Generator
		));
	}

	let mut Previous:Option<(String, String)> = None;

	let mut Seen_Pairs:BTreeSet<(String, String)> = BTreeSet::new();

	let mut Derived_Families:BTreeSet<String> = BTreeSet::new();

	let mut Surface_State:BTreeMap<String, (bool, bool)> = BTreeMap::new();

	let mut Exact_Certificates = 0usize;

	let mut Behavioural = 0usize;

	let mut Structural = 0usize;

	let mut Sum_Checks = 0usize;

	let mut Sum_Passed = 0usize;

	let mut Sum_Failed = 0usize;

	let mut Sum_Unsupported = 0usize;

	let mut Sum_Gaps = 0usize;

	for (Index, Row) in Manifest.Certificates.iter().enumerate() {
		let Label =
			format!("certificates[{Index}] ({} / {})", Row.Surface, Row.Family);

		let Pair =
			(Row.Surface.to_ascii_lowercase(), Row.Family.to_ascii_lowercase());

		if !Seen_Pairs.insert(Pair) {
			Problems.push(format!(
				"{Label}: duplicate (surface, family) certificate row"
			));
		}

		if Row.Surface.is_empty() {
			Problems.push(format!("{Label}: empty surface"));
		}

		if Row.Family.is_empty() {
			Problems.push(format!("{Label}: empty family"));
		}

		if Row.Suite.is_empty() {
			Problems.push(format!("{Label}: empty suite"));
		}

		match &Previous {
			Some((Surface, Family)) => {
				let Current = (Row.Surface.as_str(), Row.Family.as_str());

				if Current < (Surface.as_str(), Family.as_str()) {
					Problems.push(format!(
						"{Label}: certificates are not sorted by surface then family"
					));
				}
			},

			None => {},
		}

		Previous = Some((Row.Surface.clone(), Row.Family.clone()));

		if !matches!(Row.Oracle.as_str(), "Behavioural" | "Structural") {
			Problems.push(format!(
				"{Label}: oracle `{}` is not Behavioural or Structural",
				Row.Oracle
			));
		}

		let Oracle_Behavioural = Row.Oracle == "Behavioural";

		let Oracle_Structural = Row.Oracle == "Structural";

		if Row.Passed + Row.Failed + Row.Unsupported + Row.Gaps != Row.Checks {
			Problems.push(format!(
				"{Label}: passed {} + failed {} + unsupported {} + gaps {} != checks {}",
				Row.Passed, Row.Failed, Row.Unsupported, Row.Gaps, Row.Checks
			));
		}

		let (Expected_Exact, All_Passed) = Check_Row(Row);

		if Row.Exact != Expected_Exact {
			Problems.push(format!(
				"{Label}: exact {} disagrees with oracle `{}` and checks \
				 {}/{}/{}/{} (expected exact {Expected_Exact})",
				Row.Exact,
				Row.Oracle,
				Row.Passed,
				Row.Failed,
				Row.Unsupported,
				Row.Gaps
			));
		}

		let Expected_Fidelity = match Expected_Exact {
			true => "Exact",

			false => "Unverified",
		};

		if Row.Fidelity != Expected_Fidelity {
			Problems.push(format!(
				"{Label}: fidelity `{}` is not `{Expected_Fidelity}`",
				Row.Fidelity
			));
		}

		if Oracle_Structural && (Row.Exact || Row.Fidelity != "Unverified") {
			Problems.push(format!(
				"{Label}: structural certificate must never certify Exact"
			));
		}

		if Row.Exact {
			Exact_Certificates += 1;
		}

		if Oracle_Behavioural {
			Behavioural += 1;
		} else if Oracle_Structural {
			Structural += 1;
		}

		Sum_Checks += Row.Checks;

		Sum_Passed += Row.Passed;

		Sum_Failed += Row.Failed;

		Sum_Unsupported += Row.Unsupported;

		Sum_Gaps += Row.Gaps;

		Derived_Families.insert(Row.Family.clone());

		let State =
			Surface_State.entry(Row.Surface.clone()).or_insert((true, false));

		State.0 &= All_Passed;

		State.1 |= Oracle_Behavioural;
	}

	let Derived_Families:Vec<String> = Derived_Families.into_iter().collect();

	if Manifest.Families != Derived_Families {
		Problems.push(format!(
			"families: recorded {} entries, derived {} sorted unique \
			 families from the certificate rows",
			Manifest.Families.len(),
			Derived_Families.len()
		));
	}

	let Derived_Exact_Surfaces:Vec<String> = Surface_State
		.into_iter()
		.filter(|(_, (All_Passed, Behavioural))| *All_Passed && *Behavioural)
		.map(|(Surface, _)| Surface)
		.collect();

	if Manifest.Exact_Surfaces != Derived_Exact_Surfaces {
		Problems.push(format!(
			"exact-surfaces: recorded {} entries, derived {} sorted unique \
			 surfaces whose every certificate passed with at least one \
			 behavioural certificate",
			Manifest.Exact_Surfaces.len(),
			Derived_Exact_Surfaces.len()
		));
	}

	if Manifest.Counts.Certificates != Manifest.Certificates.len() {
		Problems.push(format!(
			"counts-certificates: recorded {}, rows {}",
			Manifest.Counts.Certificates,
			Manifest.Certificates.len()
		));
	}

	if Manifest.Counts.Exact_Certificates != Exact_Certificates {
		Problems.push(format!(
			"counts-exact-certificates: recorded {}, rows {Exact_Certificates}",
			Manifest.Counts.Exact_Certificates
		));
	}

	if Manifest.Counts.Exact_Surfaces != Manifest.Exact_Surfaces.len() {
		Problems.push(format!(
			"counts-exact-surfaces: recorded {}, rows {}",
			Manifest.Counts.Exact_Surfaces,
			Manifest.Exact_Surfaces.len()
		));
	}

	if Manifest.Counts.Families != Manifest.Families.len() {
		Problems.push(format!(
			"counts-families: recorded {}, rows {}",
			Manifest.Counts.Families,
			Manifest.Families.len()
		));
	}

	let Report = &Manifest.Report;

	for (Field, Recorded, Derived) in [
		("checks", Report.Checks, Sum_Checks),
		("passed", Report.Passed, Sum_Passed),
		("failed", Report.Failed, Sum_Failed),
		("unsupported", Report.Unsupported, Sum_Unsupported),
		("gaps", Report.Gaps, Sum_Gaps),
	] {
		if Recorded != Derived {
			Problems.push(format!(
				"report-{Field}: recorded {Recorded}, certificate rows sum to \
				 {Derived}"
			));
		}
	}

	let Expected_Fidelity = match Report.Exact {
		true => "Exact",

		false => "Unverified",
	};

	if Report.Fidelity != Expected_Fidelity {
		Problems.push(format!(
			"report-fidelity: recorded `{}` with report.exact {} (expected \
			 `{Expected_Fidelity}`)",
			Report.Fidelity, Report.Exact
		));
	}

	if Report.Exact {
		if Report.Suites == 0 {
			Problems.push(String::from(
				"report-exact: report.suites is zero; an empty report certifies \
				 nothing",
			));
		}

		if Report.Checks == 0 {
			Problems.push(String::from(
				"report-exact: report.checks is zero; an empty report certifies \
				 nothing",
			));
		}

		if Report.Passed != Report.Checks
			|| Report.Failed != 0
			|| Report.Unsupported != 0
			|| Report.Gaps != 0
		{
			Problems.push(format!(
				"report-exact: report claims exact with passed {}/{}, failed \
				 {}, unsupported {}, gaps {}",
				Report.Passed,
				Report.Checks,
				Report.Failed,
				Report.Unsupported,
				Report.Gaps
			));
		}

		if Behavioural == 0 {
			Problems.push(String::from(
				"report-exact: no behavioural certificate supports report.exact",
			));
		}
	}

	Problems.sort();

	Problems.dedup();

	Problems
}

fn Refresh_Instruction() -> String {
	format!(
		"refresh with `{Manifest_Refresh_Command}` or restore the conformance \
		 sources"
	)
}

/// The Reactor conformance manifest provenance domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = Domain_ID;

	const VERSION:&'static str = Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Row in Digest_Rows(&Input.Root) {
			if Row.Kind == "Missing" || Row.SHA256.is_empty() {
				return Err(Error::Input(
					Self::ID,
					format!(
						"conformance input `{}` is missing or empty; {}",
						Row.Path,
						Refresh_Instruction()
					),
				));
			}

			Fp.Text(&Row.Path);

			Fp.Text(&Row.Kind);

			Fp.Text(&Row.SHA256);

			Fp.U64(Row.Bytes);
		}

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let At = Input.Root.join(Manifest_Relative);

		let Bytes = std::fs::read(&At).map_err(|Why| {
			Error::Input(
				Self::ID,
				format!(
					"conformance manifest {}: {Why}; {}",
					At.display(),
					Refresh_Instruction()
				),
			)
		})?;

		let Manifest:Manifest =
			serde_json::from_slice(&Bytes).map_err(|Why| {
				Error::Fn(
					Self::ID,
					format!(
						"conformance manifest {} is not valid: {Why}; {}",
						At.display(),
						Refresh_Instruction()
					),
				)
			})?;

		let Problems = Validate_Manifest(&Manifest);

		for Problem in &Problems {
			Context.Finding(
				Severity::Error,
				"conformance-manifest",
				Problem.clone(),
				None,
			);
		}

		let Exact_Certificates =
			Manifest.Certificates.iter().filter(|Row| Row.Exact).count();

		let Behavioural_Certificates = Manifest
			.Certificates
			.iter()
			.filter(|Row| Row.Oracle == "Behavioural")
			.count();

		let Structural_Certificates = Manifest
			.Certificates
			.iter()
			.filter(|Row| Row.Oracle == "Structural")
			.count();

		Ok(Output {
			Manifest_Digest:Hosted::Digest::Bytes::Fn(&Bytes),

			Manifest_Bytes:Bytes.len() as u64,

			Schema_Version:Manifest.Schema_Version,

			Manifest_Generator:Manifest.Generator.clone(),

			Certificates:Manifest.Certificates.len(),

			Exact_Certificates,

			Behavioural_Certificates,

			Structural_Certificates,

			Exact_Surfaces:Manifest.Exact_Surfaces.len(),

			Families:Manifest.Families.len(),

			Suites:Manifest.Report.Suites,

			Checks:Manifest.Report.Checks,

			Passed:Manifest.Report.Passed,

			Failed:Manifest.Report.Failed,

			Unsupported:Manifest.Report.Unsupported,

			Gaps:Manifest.Report.Gaps,

			Recorded_Report_Exact:Manifest.Report.Exact,

			Recorded_Report_Fidelity:Manifest.Report.Fidelity.clone(),

			Problems,
		})
	}

	fn Provenance(
		Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Certificate,
	) {
		Stamp(&Input.Root, Output, Certificate);
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		match Certificate_Text(&Input.Root, Output) {
			Ok(Text) => {
				vec![Artifact::New(Input.Root.join(Certificate_Relative), Text)]
			},

			Err(_) => Vec::new(),
		}
	}
}

/// Fill the canonical provenance fields of one conformance certificate.
pub fn Stamp(Root:&Path, Output:&Output, Certificate:&mut Certificate) {
	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen_Command.to_string();

	Certificate.Policy = String::from("CheckedIn");

	Certificate.Inputs = Digest_Rows(Root);

	Certificate.Outputs = Vec::new();

	Certificate.Findings = Output
		.Problems
		.iter()
		.map(|Problem| {
			Finding::New(
				Domain_ID,
				Severity::Error,
				"conformance-manifest",
				Problem.clone(),
				None,
			)
		})
		.collect();

	Certificate.Invariants = vec![
		Invariant {
			ID:String::from("ManifestSchema"),

			Ok:Output.Schema_Version == Manifest_Schema_Version
				&& Output.Manifest_Generator == Manifest_Generator,

			Detail:format!(
				"schemaVersion={} generator={}",
				Output.Schema_Version, Output.Manifest_Generator
			),
		},
		Invariant {
			ID:String::from("ManifestConsistent"),

			Ok:Output.Problems.is_empty(),

			Detail:format!(
				"problems={} certificates={} exactCertificates={} \
				 exactSurfaces={} families={}",
				Output.Problems.len(),
				Output.Certificates,
				Output.Exact_Certificates,
				Output.Exact_Surfaces,
				Output.Families
			),
		},
		Invariant {
			ID:String::from("ExactRequiresBehavioural"),

			Ok:Output.Exact_Certificates <= Output.Behavioural_Certificates
				&& Output.Behavioural_Certificates
					+ Output.Structural_Certificates
					== Output.Certificates,

			Detail:format!(
				"behavioural={} structural={} exact={}",
				Output.Behavioural_Certificates,
				Output.Structural_Certificates,
				Output.Exact_Certificates
			),
		},
	];

	let mut Metadata:BTreeMap<String, serde_json::Value> = BTreeMap::new();

	Metadata.insert(
		String::from("Evidence"),
		serde_json::json!("RecordedManifestOnly"),
	);

	Metadata.insert(
		String::from("BehaviouralSuitesExecuted"),
		serde_json::json!(false),
	);

	Metadata.insert(
		String::from("ManifestRefresh"),
		serde_json::json!(Manifest_Refresh_Command),
	);

	Metadata.insert(
		String::from("SchemaVersion"),
		serde_json::json!(Output.Schema_Version),
	);

	Metadata.insert(
		String::from("ManifestGenerator"),
		serde_json::json!(Output.Manifest_Generator),
	);

	Metadata.insert(
		String::from("ManifestDigest"),
		serde_json::json!(Output.Manifest_Digest),
	);

	Metadata.insert(
		String::from("ManifestBytes"),
		serde_json::json!(Output.Manifest_Bytes),
	);

	Metadata.insert(
		String::from("Certificates"),
		serde_json::json!(Output.Certificates),
	);

	Metadata.insert(
		String::from("ExactCertificates"),
		serde_json::json!(Output.Exact_Certificates),
	);

	Metadata.insert(
		String::from("BehaviouralCertificates"),
		serde_json::json!(Output.Behavioural_Certificates),
	);

	Metadata.insert(
		String::from("StructuralCertificates"),
		serde_json::json!(Output.Structural_Certificates),
	);

	Metadata.insert(
		String::from("ExactSurfaces"),
		serde_json::json!(Output.Exact_Surfaces),
	);

	Metadata
		.insert(String::from("Families"), serde_json::json!(Output.Families));

	Metadata.insert(String::from("Suites"), serde_json::json!(Output.Suites));

	Metadata.insert(String::from("Checks"), serde_json::json!(Output.Checks));

	Metadata.insert(String::from("Passed"), serde_json::json!(Output.Passed));

	Metadata.insert(String::from("Failed"), serde_json::json!(Output.Failed));

	Metadata.insert(
		String::from("Unsupported"),
		serde_json::json!(Output.Unsupported),
	);

	Metadata.insert(String::from("Gaps"), serde_json::json!(Output.Gaps));

	Metadata.insert(
		String::from("RecordedReportExact"),
		serde_json::json!(Output.Recorded_Report_Exact),
	);

	Metadata.insert(
		String::from("RecordedReportFidelity"),
		serde_json::json!(Output.Recorded_Report_Fidelity),
	);

	Certificate.Metadata = Metadata;
}

/// Render the canonical `Land.Certificate/1` certificate for `Output` without
/// writing it.
///
/// # Errors
///
/// Returns a message when the input fingerprint or serialization fails.
pub fn Certificate_Text(Root:&Path, Output:&Output) -> Result<String, String> {
	let Input = Input { Root:Root.to_path_buf() };

	let Key = Machine::New()
		.Key_Of::<Domain>(&Input)
		.map_err(|Why| format!("conformance certificate key: {Why}"))?;

	let mut Certificate = Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Domain_ID.to_string(),

		Generator:String::new(),

		Version:Domain_Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:BTreeMap::new(),
	};

	Stamp(Root, Output, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.map_err(|Why| format!("conformance certificate: {Why}"))
}
