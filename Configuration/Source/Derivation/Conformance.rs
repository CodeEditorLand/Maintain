//! # Derivation::Conformance: canonical provenance for recorded Reactor conformance rows
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root holding the deterministic conformance
//!   certificate evidence in the typed
//!   `Store::Derived::Kind::ReactorConformanceCertificate` rows of
//!   `Target/Knowledge.redb` and the conformance producer/contract sources
//!   listed in `Inputs`.
//! - `Fingerprint` digests the canonical derived-row digest and byte length of
//!   the typed evidence plus every declared source through
//!   `Provenance::Digest::Declared::Input::Fn` (the ReactorConformance `.rs` tree and the
//!   Reactor conformance contract as `Glob` rows); any row or
//!   conformance-source change changes the key.
//! - `Derive` reads the typed rows, validates their shape and conformance
//!   semantics, and returns a typed `Output`. It never writes and never runs a
//!   behavioural suite.
//! - Validation enforces the Reactor conformance rules on the recorded rows:
//!   rows are sorted by raw `(endpoint, family)` and at most one row exists per
//!   ASCII case-insensitive `(endpoint, family)` group (duplicate spellings
//!   that differ only in letter case are rejected); `exact` only for a
//!   `Behavioural` certificate with at least one check and every check passed
//!   (`failed == unsupported == gaps == 0`); `fidelity` is `Exact` only when
//!   `exact`; structural certificates are never `Exact`; `exactEndpoints`
//!   equals the endpoints whose every certificate passed and which have at
//!   least one behavioural certificate; `families`, `counts` and the report
//!   totals/fidelity agree with the certificate rows.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator
//!   `Maintain Conformance`, the catalog regeneration command, `CheckedIn`
//!   policy, the source digest rows as `Inputs`, the typed-row evidence digest
//!   and counts as metadata, invariants and metadata recording that the
//!   evidence is the recorded rows only.
//! - `Artifacts` emits one canonical certificate beside the typed evidence:
//!   `Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/
//!   Certificates.certificate.json`. `Outcome.Certificate` and the emitted
//!   certificate are the same document.
//!
//! ## Limits
//!
//! - The rows are evidence of a compiled conformance report produced by
//!   `Mountain::IPC::ReactorConformance::Report::Export`; this domain attests
//!   their canonical digest and recorded verdicts. It does not execute the
//!   behavioural suites and cannot prove the recorded results were freshly
//!   observed.
//! - Per-suite non-emptiness and the `report.suites` count are carried by the
//!   report-level `Report` summary row, never reconstructed from
//!   per-certificate rows; the gated export test `Test/CertificatesExport.rs`
//!   owns that report-level assertion.
//! - Refreshing the rows still requires the gated conformance test run
//!   (`LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib
//!   --features ReactorBackend ReactorConformance -- IPC::ReactorConformance`);
//!   this domain only re-attests the refreshed rows.
//! - The rows live in build-local `Target/Knowledge.redb`; a fresh checkout has
//!   none until the gated export test runs, so this domain refuses with the
//!   refresh instruction instead of reading a checked-in manifest.
//! - Changing a conformance source without re-running the suites invalidates
//!   the certificate (its source digest is stale); re-emitting the certificate
//!   then attests the old rows again until the suites are re-run.

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.Conformance";

/// Derivation version; bump when the validated shape or emitted certificate
/// can change.
pub const Domain_Version: &str = "conformance/3";

/// Producer recorded in the certificate and generation ledger.
pub const Generator: &str = "Maintain Conformance";

/// Exact catalog command that re-emits the canonical certificate.
pub const Regen_Command: &str =
	"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Generator,
		Domain_Version,
		Domain_ID,
		Regen_Command,
	)
}

/// Exact gated test command that re-runs the suites and publishes the
/// deterministic typed conformance rows. This domain never runs it.
pub const Manifest_Refresh_Command: &str = "LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance";

/// Typed evidence table identity in `Target/Knowledge.redb`.
pub const Evidence_Table: &str =
	"Target/Knowledge.redb#DerivedReactorConformanceCertificate";

/// Key of the report-level summary row in the typed evidence; must match
/// `Mountain::IPC::ReactorConformance::Report::Export::Summary_Key`.
pub const Summary_Key: &str = "Report";

/// Committed canonical `Land.Certificate/1` envelope emitted by this domain,
/// relative to the Land root.
pub const Certificate_Relative: &str = "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json";

/// Recorded manifest schema version understood by this domain.
pub const Manifest_Schema_Version: u32 = 2;

/// Stable producer name recorded inside the summary row.
pub const Manifest_Generator: &str =
	"Mountain::IPC::ReactorConformance::Report::Export";

/// Declared source inputs of the derivation: every Rust source below the
/// ReactorConformance tree (two glob depths so both top-level and nested suite
/// files are covered regardless of separator matching) and the Reactor
/// conformance contract sources. The typed evidence is read from
/// `Target/Knowledge.redb` and bound by `Manifest_Digest`.
pub const Inputs: &[&str] = &[
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",
	"Substrate/Reactor/Source/Conformance.rs",
	"Substrate/Reactor/Source/Conformance/*.rs",
];

/// Typed input of the conformance provenance derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

/// Typed in-memory output: the recorded row facts this domain validated.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Canonical derived-row digest of the typed conformance evidence.
	pub Manifest_Digest: String,

	/// Encoded byte length of the typed conformance evidence rows.
	pub Manifest_Bytes: u64,

	/// Recorded summary-row schema version.
	pub Schema_Version: u32,

	/// Recorded summary-row producer.
	pub Manifest_Generator: String,

	/// Recorded certificate rows.
	pub Certificates: usize,

	/// Recorded rows with `exact == true`.
	pub Exact_Certificates: usize,

	/// Recorded rows with `oracle == "Behavioural"`.
	pub Behavioural_Certificates: usize,

	/// Recorded rows with `oracle == "Structural"`.
	pub Structural_Certificates: usize,

	/// Recorded exact endpoints.
	pub Exact_Endpoints: usize,

	/// Recorded certificate families.
	pub Families: usize,

	/// Recorded suite count in the report summary.
	pub Suites: usize,

	/// Recorded total checks in the report summary.
	pub Checks: usize,

	/// Recorded passing checks in the report summary.
	pub Passed: usize,

	/// Recorded failing checks in the report summary.
	pub Failed: usize,

	/// Recorded unsupported checks in the report summary.
	pub Unsupported: usize,

	/// Recorded gap checks in the report summary.
	pub Gaps: usize,

	/// Recorded `report.exact` value; never a fresh behavioural verdict.
	pub Recorded_Report_Exact: bool,

	/// Recorded `report.fidelity` value.
	pub Recorded_Report_Fidelity: String,

	/// Deterministic consistency problems; empty means the recorded rows are
	/// internally consistent and obey the conformance exactness rules.
	pub Problems: Vec<String>,
}

impl Output {
	/// Whether the recorded rows are internally consistent.
	pub fn Ok(&self) -> bool { self.Problems.is_empty() }
}

#[derive(Debug, Clone)]
struct Manifest {
	Schema_Version: u32,

	Generator: String,

	Report: Report_Summary,

	Counts: Counts,

	Families: Vec<String>,

	Exact_Endpoints: Vec<String>,

	Certificates: Vec<Certificate_Row>,
}

#[derive(Debug, Clone)]
struct Report_Summary {
	Checks: usize,

	Exact: bool,

	Failed: usize,

	Fidelity: String,

	Gaps: usize,

	Passed: usize,

	Suites: usize,

	Unsupported: usize,
}

#[derive(Debug, Clone)]
struct Counts {
	Certificates: usize,

	Exact_Certificates: usize,

	Exact_Endpoints: usize,

	Families: usize,
}

#[derive(Debug, Clone)]
struct Certificate_Row {
	Checks: usize,

	Exact: bool,

	Failed: usize,

	Family: String,

	Fidelity: String,

	Gaps: usize,

	Oracle: String,

	Passed: usize,

	Suite: String,

	Endpoint: String,

	Unsupported: usize,
}

struct Evidence {
	Manifest: Manifest,

	Digest: String,

	Bytes: u64,
}

fn Column<'a>(
	Row: &'a Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<&'a Store::Derived::Value::DerivedValueEnum, String> {
	Row.Column(Name).ok_or_else(|| {
		format!("typed conformance row `{}` has no column `{Name}`", Row.Key)
	})
}

fn Text_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<String, String> {
	match Column(Row, Name)? {
		Store::Derived::Value::DerivedValueEnum::Text(Value) => {
			Ok(Value.clone())
		},

		Other => {
			Err(format!(
				"typed conformance row `{}` column `{Name}` is not Text: {Other:?}",
				Row.Key
			))
		},
	}
}

fn Unsigned_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<usize, String> {
	match Column(Row, Name)? {
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value) => {
			usize::try_from(*Value).map_err(|_| {
				format!(
					"typed conformance row `{}` column `{Name}` value {Value} \
					 exceeds usize",
					Row.Key
				)
			})
		},

		Other => {
			Err(format!(
				"typed conformance row `{}` column `{Name}` is not Unsigned: \
			 {Other:?}",
				Row.Key
			))
		},
	}
}

fn Flag_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<bool, String> {
	match Column(Row, Name)? {
		Store::Derived::Value::DerivedValueEnum::Flag(Value) => Ok(*Value),

		Other => {
			Err(format!(
				"typed conformance row `{}` column `{Name}` is not Flag: {Other:?}",
				Row.Key
			))
		},
	}
}

fn List_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<Vec<String>, String> {
	match Column(Row, Name)? {
		Store::Derived::Value::DerivedValueEnum::TextList(Value) => {
			Ok(Value.clone())
		},

		Other => {
			Err(format!(
				"typed conformance row `{}` column `{Name}` is not TextList: \
			 {Other:?}",
				Row.Key
			))
		},
	}
}

fn Read_Evidence(Root: &Path) -> Result<Evidence, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,
	)
	.map_err(|Why| {
		format!(
			"typed conformance evidence in {}: {Why}; {}",
			Store_Path.display(),
			Refresh_Instruction()
		)
	})?;

	let Summary =
		Rows.iter().find(|Row| Row.Key == Summary_Key).ok_or_else(|| {
			format!(
				"typed conformance evidence in {} has no `{Summary_Key}` \
				 summary row; {}",
				Store_Path.display(),
				Refresh_Instruction()
			)
		})?;

	let Schema_Version = u32::try_from(Unsigned_Column(
		Summary,
		"SchemaVersion",
	)?)
	.map_err(|_| {
		String::from("typed conformance summary SchemaVersion exceeds u32")
	})?;

	let mut Manifest = Manifest {
		Schema_Version,

		Generator: Text_Column(Summary, "Generator")?,

		Report: Report_Summary {
			Checks: Unsigned_Column(Summary, "Checks")?,

			Exact: Flag_Column(Summary, "Exact")?,

			Failed: Unsigned_Column(Summary, "Failed")?,

			Fidelity: Text_Column(Summary, "Fidelity")?,

			Gaps: Unsigned_Column(Summary, "Gaps")?,

			Passed: Unsigned_Column(Summary, "Passed")?,

			Suites: Unsigned_Column(Summary, "Suites")?,

			Unsupported: Unsigned_Column(Summary, "Unsupported")?,
		},

		Counts: Counts {
			Certificates: Unsigned_Column(Summary, "CertificateCount")?,

			Exact_Certificates: Unsigned_Column(
				Summary,
				"ExactCertificateCount",
			)?,

			Exact_Endpoints: Unsigned_Column(Summary, "ExactEndpointCount")?,

			Families: Unsigned_Column(Summary, "FamilyCount")?,
		},

		Families: List_Column(Summary, "Families")?,

		Exact_Endpoints: List_Column(Summary, "ExactEndpoints")?,

		Certificates: Vec::new(),
	};

	for Row in &Rows {
		if Row.Key == Summary_Key {
			continue;
		}

		Manifest.Certificates.push(Certificate_Row {
			Checks: Unsigned_Column(Row, "Checks")?,

			Exact: Flag_Column(Row, "Exact")?,

			Failed: Unsigned_Column(Row, "Failed")?,

			Family: Text_Column(Row, "Family")?,

			Fidelity: Text_Column(Row, "Fidelity")?,

			Gaps: Unsigned_Column(Row, "Gaps")?,

			Oracle: Text_Column(Row, "Oracle")?,

			Passed: Unsigned_Column(Row, "Passed")?,

			Suite: Text_Column(Row, "Suite")?,

			Endpoint: Text_Column(Row, "Endpoint")?,

			Unsupported: Unsigned_Column(Row, "Unsupported")?,
		});
	}

	let mut Encoded: Vec<(String, Vec<u8>)> = Vec::with_capacity(Rows.len());

	let mut Bytes = 0u64;

	for Row in &Rows {
		let Row_Bytes = Store::Derived::Codec::Encode(Row).map_err(|Why| {
			format!("encode typed conformance row `{}`: {Why}", Row.Key)
		})?;

		Bytes += Row_Bytes.len() as u64;

		Encoded.push((Row.Key.clone(), Row_Bytes));
	}

	Ok(Evidence { Manifest, Digest: Hosted::Digest::Rows::Fn(&Encoded), Bytes })
}

fn Check_Row(Row: &Certificate_Row) -> (bool, bool) {
	(
		Row.Oracle == "Behavioural"
			&& Row.Checks > 0
			&& Row.Passed == Row.Checks
			&& Row.Failed == 0
			&& Row.Unsupported == 0
			&& Row.Gaps == 0,
		Row.Checks > 0
			&& Row.Passed == Row.Checks
			&& Row.Failed == 0
			&& Row.Unsupported == 0
			&& Row.Gaps == 0,
	)
}

/// Validate every recorded conformance rule; return deterministic problems.
fn Validate_Manifest(Manifest: &Manifest) -> Vec<String> {
	let mut Problems: Vec<String> = Vec::new();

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

	let mut Previous: Option<(String, String)> = None;

	let mut Seen_Pairs: BBTreeSet<(String, String)> = BBTreeSet::new();

	let mut Derived_Families: BBTreeSet<String> = BBTreeSet::new();

	let mut Endpoint_State: BBTreeMap<String, (bool, bool)> = BBTreeMap::new();

	let mut Exact_Certificates = 0usize;

	let mut Behavioural = 0usize;

	let mut Structural = 0usize;

	let mut Sum_Checks = 0usize;

	let mut Sum_Passed = 0usize;

	let mut Sum_Failed = 0usize;

	let mut Sum_Unsupported = 0usize;

	let mut Sum_Gaps = 0usize;

	for (Index, Row) in Manifest.Certificates.iter().enumerate() {
		let Label = format!(
			"certificates[{Index}] ({} / {})",
			Row.Endpoint, Row.Family
		);

		if !Seen_Pairs.insert((
			Row.Endpoint.to_ascii_lowercase(),
			Row.Family.to_ascii_lowercase(),
		)) {
			Problems.push(format!(
				"{Label}: duplicate (endpoint, family) certificate row"
			));
		}

		if Row.Endpoint.is_empty() {
			Problems.push(format!("{Label}: empty endpoint"));
		}

		if Row.Family.is_empty() {
			Problems.push(format!("{Label}: empty family"));
		}

		if Row.Suite.is_empty() {
			Problems.push(format!("{Label}: empty suite"));
		}

		match &Previous {
			Some((Endpoint, Family)) => {
				if (Row.Endpoint.as_str(), Row.Family.as_str())
					< (Endpoint.as_str(), Family.as_str())
				{
					Problems.push(format!(
						"{Label}: certificates are not sorted by endpoint then family"
					));
				}
			},

			None => {},
		}

		Previous = Some((Row.Endpoint.clone(), Row.Family.clone()));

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
			Endpoint_State.entry(Row.Endpoint.clone()).or_insert((true, false));

		State.0 &= All_Passed;

		State.1 |= Oracle_Behavioural;
	}

	let Derived_Families: Vec<String> = Derived_Families.into_iter().collect();

	if Manifest.Families != Derived_Families {
		Problems.push(format!(
			"families: recorded {} entries, derived {} sorted unique \
			 families from the certificate rows",
			Manifest.Families.len(),
			Derived_Families.len()
		));
	}

	let Derived_Exact_Endpoints: Vec<String> = Endpoint_State
		.into_iter()
		.filter(|(_, (All_Passed, Behavioural))| *All_Passed && *Behavioural)
		.map(|(Endpoint, _)| Endpoint)
		.collect();

	if Manifest.Exact_Endpoints != Derived_Exact_Endpoints {
		Problems.push(format!(
			"exact-endpoints: recorded {} entries, derived {} sorted unique \
			 endpoints whose every certificate passed with at least one \
			 behavioural certificate",
			Manifest.Exact_Endpoints.len(),
			Derived_Exact_Endpoints.len()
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

	if Manifest.Counts.Exact_Endpoints != Manifest.Exact_Endpoints.len() {
		Problems.push(format!(
			"counts-exact-endpoints: recorded {}, rows {}",
			Manifest.Counts.Exact_Endpoints,
			Manifest.Exact_Endpoints.len()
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
		"publish typed rows with `{Manifest_Refresh_Command}` or restore the \
		 conformance sources"
	)
}

/// The recorded Reactor conformance rows provenance domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let Evidence = Read_Evidence(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text("ReactorConformanceCertificate");

		Fp.Text(&Evidence.Digest);

		Fp.U64(Evidence.Bytes);

		for Row in ::Generator::Provenance::Digest::Declared::Inputs::Fn(&Input.Root, Inputs)
		{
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
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Evidence { Manifest, Digest, Bytes } =
			Read_Evidence(&Input.Root)
				.map_err(|Why| Error::Input(Self::ID, Why))?;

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
			Manifest_Digest: Digest,

			Manifest_Bytes: Bytes,

			Schema_Version: Manifest.Schema_Version,

			Manifest_Generator: Manifest.Generator.clone(),

			Certificates: Manifest.Certificates.len(),

			Exact_Certificates,

			Behavioural_Certificates,

			Structural_Certificates,

			Exact_Endpoints: Manifest.Exact_Endpoints.len(),

			Families: Manifest.Families.len(),

			Suites: Manifest.Report.Suites,

			Checks: Manifest.Report.Checks,

			Passed: Manifest.Report.Passed,

			Failed: Manifest.Report.Failed,

			Unsupported: Manifest.Report.Unsupported,

			Gaps: Manifest.Report.Gaps,

			Recorded_Report_Exact: Manifest.Report.Exact,

			Recorded_Report_Fidelity: Manifest.Report.Fidelity.clone(),

			Problems,
		})
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Certificate,
	) {
		Stamp(&Input.Root, Output, Certificate);
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		match Certificate_Text(&Input.Root, Output) {
			Ok(Text) => {
				vec![Artifact::New(Input.Root.join(Certificate_Relative), Text)]
			},

			Err(_) => Vec::new(),
		}
	}
}

/// Fill the canonical provenance fields of one conformance certificate.
pub fn Stamp(Root: &Path, Output: &Output, Certificate: &mut Certificate) {
	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = ::Generator::Provenance::Digest::Declared::Inputs::Fn(Root, Inputs);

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
			ID: String::from("ManifestSchema"),

			Ok: Output.Schema_Version == Manifest_Schema_Version
				&& Output.Manifest_Generator == Manifest_Generator,

			Detail: format!(
				"schemaVersion={} generator={}",
				Output.Schema_Version, Output.Manifest_Generator
			),
		},
		Invariant {
			ID: String::from("ManifestConsistent"),

			Ok: Output.Problems.is_empty(),

			Detail: format!(
				"problems={} certificates={} exactCertificates={} \
				 exactEndpoints={} families={}",
				Output.Problems.len(),
				Output.Certificates,
				Output.Exact_Certificates,
				Output.Exact_Endpoints,
				Output.Families
			),
		},
		Invariant {
			ID: String::from("ExactRequiresBehavioural"),

			Ok: Output.Exact_Certificates <= Output.Behavioural_Certificates
				&& Output.Behavioural_Certificates
					+ Output.Structural_Certificates
					== Output.Certificates,

			Detail: format!(
				"behavioural={} structural={} exact={}",
				Output.Behavioural_Certificates,
				Output.Structural_Certificates,
				Output.Exact_Certificates
			),
		},
	];

	let mut Metadata: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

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
		String::from("EvidenceTable"),
		serde_json::json!(Evidence_Table),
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
		String::from("ExactEndpoints"),
		serde_json::json!(Output.Exact_Endpoints),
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
pub fn Certificate_Text(
	Root: &Path,

	Output: &Output,
) -> Result<String, String> {
	let Input = Input { Root: Root.to_path_buf() };

	let Key = Machine::New()
		.Key_Of::<Domain>(&Input)
		.map_err(|Why| format!("conformance certificate key: {Why}"))?;

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

	Stamp(Root, Output, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Why| format!("conformance certificate: {Why}"))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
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
