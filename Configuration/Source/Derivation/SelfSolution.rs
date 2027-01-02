//! # Derivation::SelfSolution: canonical self-solution fixed-point/parity/conformance certificate domain
//!
//! ## Contract
//!
//! - Input { Root }: the Land root holding the canonical self-solution owner
//!   sources listed in Inputs (Carrier::Ontology::SelfSolution barrel +
//!   SelfSolution/**, Ontology.rs, ConnectorModel Projection owner, the
//!   TypeScript SelfSolution mirror, and the Maintain self-solution
//!   validator/gate).
//! - Fingerprint digests every declared input through
//!   Generator::Provenance::Digest::Declared::Inputs::Fn; any missing input is an
//!   Error::Input naming the path.
//! - Derive is pure and read-only: it builds
//!   Common::Notice::Canonical_Register(), validates the register, measures
//!   Scope:Land through Common::Notice::Check_Exactness, and returns the typed
//!   Output (descriptor/realized digests, fixed point equivalence/stability, VS
//!   Code Rust/Node parity passed/total, conformance/certificate counts,
//!   coverage/fulfillment, absence counts, residual gaps and exactness) plus
//!   deterministic Problems. Laws enforced: register valid, coverage complete,
//!   zero Missing/Stub/FallbackOnly, fixed point digest equation holds (S =
//!   Realize(SystemDescriptor(S))), stability only with zero residual gaps,
//!   parity and conformance and certificate claims hold, and an inexact scope
//!   must declare an explicit residual gap Placeholder (verification-pending is
//!   allowed, hidden incompleteness is not).
//! - Provenance stamps the canonical Land.Certificate/1 fields: generator
//!   Maintain SelfSolution, BuildOnly policy (no checked-in artifact), every
//!   declared input digest as Inputs, typed findings, seven invariants
//!   (RegisterValid, CoverageComplete, FixedPointEquivalent, ParityHolds,
//!   ConformanceHolds, CertificateHolds, ExplicitResidualGap) and metadata
//!   recording the descriptor digest, exactness and verification-pending state.
//! - Registration in Derivation::Catalog / GeneratorRegistry::Derivation::Derivations::Fn and
//!   publication of the register/certificate rows to Store::Derived (new typed
//!   Kind + Tabular table + Schema/Codec) are tracked follow-ups because those
//!   owners are outside this domain module; this module is the pure certificate
//!   producer those owners consume.
//!
//! ## Limits
//!
//! - Attests the canonical in-memory register and its digest-keyed claims only;
//!   it does not run cargo tests, Maintain Validate or the Gate, and it does
//!   not write Target/Knowledge.redb.
//! - Verification stays deferred until the authorized verification phase
//!   (task-190); the canonical register remains verification-pending with its
//!   explicit Deferred Placeholder.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Common::Notice::{Canonical_Register, Check_Exactness};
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
		Severity,
	},
};

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.SelfSolution";

/// Derivation version; bump when the validated shape or certificate can change.
pub const Domain_Version: &str = "self-solution/1";

/// Producer recorded in the certificate and generation ledger.
pub const Generator: &str = "Maintain SelfSolution";

/// Exact catalog command that re-emits the build-only certificate.
pub const Regen_Command: &str =
	"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.SelfSolution";

/// Build-only canonical certificate emitted by this domain, relative to the
/// Land root.
pub const Certificate_Relative: &str =
	"Target/SelfSolution/SelfSolution.certificate.json";

/// Canonical repository-relative inputs, in fingerprint order.
pub const Inputs: &[&str] = &[
	"Substrate/Carrier/Source/Ontology/SelfSolution.rs",
	"Substrate/Carrier/Source/Ontology/SelfSolution/*.rs",
	"Substrate/Carrier/Source/Ontology.rs",
	"Substrate/Carrier/Source/ConnectorModel.rs",
	"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",
	"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Self_Solution_Check.rs",
];

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Generator,
		Domain_Version,
		Domain_ID,
		Regen_Command,
	)
	.With_Policy("BuildOnly")
}

/// Typed input of the self-solution derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

/// Typed output of the self-solution derivation: canonical register claims in
/// Container units.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Descriptor identity described by the register.
	pub Descriptor_ID: String,

	/// Canonical digest of the declared SystemDescriptor.
	pub Descriptor_Digest: String,

	/// Canonical digest of the realized descriptor.
	pub Realized_Digest: String,

	/// Whether the fixed point digest equation S =
	/// Realize(SystemDescriptor(S)) holds.
	pub FixedPoint_Equivalent: bool,

	/// Whether the fixed point is stable (equivalent, resolved and zero
	/// residual gaps).
	pub FixedPoint_Stable: bool,

	/// Whether every VS Code Rust/Node parity obligation holds.
	pub Parity_Holds: bool,

	/// Passed required parity obligations in Container units.
	pub Parity_Passed: u64,

	/// Total required parity obligations in Container units.
	pub Parity_Total: u64,

	/// Whether every realization conformance row holds.
	pub Conformance_Holds: bool,

	/// Number of conformance rows.
	pub Conformance_Count: u64,

	/// Whether every certificate holds with resolved evidence.
	pub Certificate_Holds: bool,

	/// Number of certificate rows.
	pub Certificate_Count: u64,

	/// Required Containers in Scope:Land.
	pub Required: u64,

	/// Covered required Containers.
	pub Covered: u64,

	/// Fulfilled (Verified) required Containers.
	pub Fulfilled: u64,

	/// Missing required Containers.
	pub Missing: u64,

	/// Stub required Containers.
	pub Stub: u64,

	/// FallbackOnly required Containers.
	pub FallbackOnly: u64,

	/// Explicit unresolved residual gap Placeholders.
	pub Residual_Gaps: u64,

	/// Whether Scope:Land is an exact solution of itself (verification
	/// proven).
	pub Exact: bool,

	/// Whether the canonical register validates.
	pub Register_Valid: bool,

	/// Whether the exactness report validates.
	pub Report_Valid: bool,

	/// Deterministic law violations; empty when the self-solution laws hold.
	pub Problems: Vec<String>,
}

/// The self-solution derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Row in ::Generator::Provenance::Digest::Declared::Inputs::Fn(&Input.Root, Inputs)
		{
			if Row.Kind == "Missing" || Row.SHA256.is_empty() {
				return Err(Error::Input(
					Self::ID,
					format!(
						"self-solution input is missing or empty: {}",
						Row.Path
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
		_Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let mut Register = Canonical_Register();

		let mut Problems: Vec<String> = Vec::new();

		match crate::Functionality::Catalog() {
			Ok(Catalog) => {
				let Rows: Vec<Common::Notice::Functionality> =
					Catalog.Rows().iter().map(|Each| (*Each).clone()).collect();

				let (Extra, Gaps) =
					Common::Notice::Functionality_Requirements(&Rows);

				if let Err(Why) = Common::Notice::Extend_Register_With_Gaps(
					&mut Register,
					Extra,
					Vec::new(),
					Gaps,
				) {
					Problems.push(format!(
						"functionality-extension-invalid: {Why}"
					));
				}
			},

			Err(Why) => {
				Problems
					.push(format!("functionality-catalog-unavailable: {Why}"))
			},
		}

		let Register_Valid = Register.Validate().is_ok();

		if let Err(Why) = Register.Validate() {
			Problems.push(format!("register-invalid: {Why}"));
		}

		let mut Output = Output {
			Descriptor_ID: String::new(),

			Descriptor_Digest: String::new(),

			Realized_Digest: String::new(),

			FixedPoint_Equivalent: false,

			FixedPoint_Stable: false,

			Parity_Holds: false,

			Parity_Passed: 0,

			Parity_Total: 0,

			Conformance_Holds: false,

			Conformance_Count: Register.Body.Conformances.len() as u64,

			Certificate_Holds: false,

			Certificate_Count: Register.Body.Certificates.len() as u64,

			Required: 0,

			Covered: 0,

			Fulfilled: 0,

			Missing: 0,

			Stub: 0,

			FallbackOnly: 0,

			Residual_Gaps: 0,

			Exact: false,

			Register_Valid,

			Report_Valid: false,

			Problems: Vec::new(),
		};

		if let Some(Row) = Register.Descriptor_Of("SystemDescriptor:Land") {
			Output.Descriptor_ID = Row.Body.DescriptorID.clone();

			Output.Descriptor_Digest = Row.Body.Digest.clone();
		}

		if let Some(Row) = Register.Body.FixedPoints.values().next() {
			Output.Realized_Digest = Row.Body.RealizedDigest.clone();

			Output.FixedPoint_Equivalent = Row.Body.Equivalent;

			Output.FixedPoint_Stable = Row.Body.Stable;
		}

		let mut Passed = 0u64;

		let mut Total = 0u64;

		let mut Parity_Holds = !Register.Body.Parities.is_empty();

		for Row in Register.Body.Parities.values() {
			Passed += Row.Body.Passed.Value();

			Total += Row.Body.Total.Value();

			if !Row.Body.Holds {
				Parity_Holds = false;
			}
		}

		Output.Parity_Holds = Parity_Holds;

		Output.Parity_Passed = Passed;

		Output.Parity_Total = Total;

		Output.Conformance_Holds = !Register.Body.Conformances.is_empty()
			&& Register.Body.Conformances.values().all(|Each| Each.Body.Holds);

		match Check_Exactness(&Register, "Scope:Land") {
			Ok(Row) => {
				Output.Report_Valid = Row.Validate().is_ok();

				if let Err(Why) = Row.Validate() {
					Problems.push(format!("report-invalid: {Why}"));
				}

				Output.Required = Row.Body.Required.Value();

				Output.Covered = Row.Body.Covered.Value();

				Output.Fulfilled = Row.Body.Fulfilled.Value();

				Output.Missing = Row.Body.Missing.Value();

				Output.Stub = Row.Body.Stub.Value();

				Output.FallbackOnly = Row.Body.FallbackOnly.Value();

				Output.Residual_Gaps = Row.Body.ResidualGaps.Value();

				Output.Exact = Row.Body.Exact;

				Output.Certificate_Holds = Row.Body.CertificateHolds;

				if Output.Covered != Output.Required {
					Problems.push(format!(
						"coverage-incomplete: {}/{}",
						Output.Covered, Output.Required
					));
				}

				if Output.Missing > 0
					|| Output.Stub > 0
					|| Output.FallbackOnly > 0
				{
					Problems.push(format!(
						"unresolved-absence: missing={} stub={} fallbackOnly={}",
						Output.Missing, Output.Stub, Output.FallbackOnly
					));
				}

				if !Output.Exact && Output.Residual_Gaps == 0 {
					Problems.push(String::from(
						"inexact-without-residual-gap: scope is not exact and declares no residual gap Placeholder",
					));
				}
			},

			Err(Why) => Problems.push(format!("exactness-unresolved: {Why}")),
		}

		if !Output.FixedPoint_Equivalent {
			Problems.push(String::from(
				"fixed-point-not-equivalent: S = Realize(SystemDescriptor(S)) digest equation does not hold",
			));
		}

		if !Output.FixedPoint_Stable && Output.Residual_Gaps == 0 {
			Problems.push(String::from(
				"fixed-point-unstable: fixed point is not stable and declares no residual gap Placeholder",
			));
		}

		if !Output.Parity_Holds {
			Problems.push(String::from(
				"parity-not-holding: VS Code Rust/Node parity obligations do not all hold",
			));
		}

		if !Output.Conformance_Holds {
			Problems.push(String::from(
				"conformance-not-holding: realization conformance rows do not all hold",
			));
		}

		if !Output.Certificate_Holds {
			Problems.push(String::from(
				"certificate-not-holding: certificates do not all hold with resolved evidence",
			));
		}

		Problems.sort();

		Problems.dedup();

		for Problem in &Problems {
			Context.Finding(
				Severity::Error,
				"self-solution",
				Problem.clone(),
				None,
			);
		}

		Output.Problems = Problems;

		Ok(Output)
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

	fn Artifacts(
		_Input: &Self::Input,

		_Output: &Self::Output,
	) -> Vec<Artifact> {
		Vec::new()
	}
}

/// Build the canonical SelfSolutionCertificate derived row for one output,
/// keyed by certificate/subject ID.
pub fn Rows(
	Output: &Output,

	Provenance: &str,

	Source_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Key = match Output.Descriptor_ID.is_empty() {
		true => String::from(Domain_ID),

		false => Output.Descriptor_ID.clone(),
	};

	let Text = |Name: &str, Value: &str| {
		Store::Derived::Column::DerivedColumn {
			Name: Name.to_string(),

			Value: Store::Derived::Value::DerivedValueEnum::Text(
				Value.to_string(),
			),
		}
	};

	let Flag = |Name: &str, Value: bool| {
		Store::Derived::Column::DerivedColumn {
			Name: Name.to_string(),

			Value: Store::Derived::Value::DerivedValueEnum::Flag(Value),
		}
	};

	let Unsigned = |Name: &str, Value: u64| {
		Store::Derived::Column::DerivedColumn {
			Name: Name.to_string(),

			Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
		}
	};

	let Values = vec![
		Unsigned("Certificate_Count", Output.Certificate_Count),
		Flag("Certificate_Holds", Output.Certificate_Holds),
		Unsigned("Conformance_Count", Output.Conformance_Count),
		Flag("Conformance_Holds", Output.Conformance_Holds),
		Unsigned("Covered", Output.Covered),
		Text("Descriptor_Digest", &Output.Descriptor_Digest),
		Text("Descriptor_ID", &Output.Descriptor_ID),
		Flag("Exact", Output.Exact),
		Unsigned("FallbackOnly", Output.FallbackOnly),
		Flag("FixedPoint_Equivalent", Output.FixedPoint_Equivalent),
		Flag("FixedPoint_Stable", Output.FixedPoint_Stable),
		Unsigned("Fulfilled", Output.Fulfilled),
		Unsigned("Missing", Output.Missing),
		Flag("Parity_Holds", Output.Parity_Holds),
		Unsigned("Parity_Passed", Output.Parity_Passed),
		Unsigned("Parity_Total", Output.Parity_Total),
		Store::Derived::Column::DerivedColumn {
			Name: String::from("Problems"),

			Value: Store::Derived::Value::DerivedValueEnum::TextList(
				Output.Problems.clone(),
			),
		},
		Text("Realized_Digest", &Output.Realized_Digest),
		Flag("Register_Valid", Output.Register_Valid),
		Flag("Report_Valid", Output.Report_Valid),
		Unsigned("Required", Output.Required),
		Unsigned("Residual_Gaps", Output.Residual_Gaps),
		Unsigned("Stub", Output.Stub),
		Flag("VerificationPending", !Output.Exact),
	];

	vec![Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::SelfSolutionCertificate,

		Key,

		Values,

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}]
}

/// Publish the canonical SelfSolutionCertificate row through
/// `Store::Derived::Publish::Fn`.
pub fn Publish(Store_Path: &Path, Output: &Output) -> Result<usize, String> {
	let Source_Digest = match Output.Descriptor_Digest.len() == 64
		&& Output.Descriptor_Digest.bytes().all(|Each| Each.is_ascii_hexdigit())
	{
		true => Output.Descriptor_Digest.clone(),

		false => String::new(),
	};

	let Rows = Rows(Output, Generator, &Source_Digest);

	Store::Derived::Publish::Fn(Store_Path, &Rows)
}

/// Fill the canonical provenance fields of one self-solution certificate.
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
				"self-solution",
				Problem.clone(),
				None,
			)
		})
		.collect();

	Certificate.Invariants = vec![
		Invariant {
			ID: String::from("RegisterValid"),

			Ok: Output.Register_Valid,

			Detail: format!(
				"descriptor={} certificateCount={}",
				Output.Descriptor_ID, Output.Certificate_Count
			),
		},
		Invariant {
			ID: String::from("CoverageComplete"),

			Ok: Output.Covered == Output.Required
				&& Output.Missing == 0
				&& Output.Stub == 0
				&& Output.FallbackOnly == 0,

			Detail: format!(
				"covered={}/{} fulfilled={} residualGaps={}",
				Output.Covered,
				Output.Required,
				Output.Fulfilled,
				Output.Residual_Gaps
			),
		},
		Invariant {
			ID: String::from("FixedPointEquivalent"),

			Ok: Output.FixedPoint_Equivalent,

			Detail: format!(
				"descriptorDigest={} realizedDigest={} stable={}",
				Output.Descriptor_Digest,
				Output.Realized_Digest,
				Output.FixedPoint_Stable
			),
		},
		Invariant {
			ID: String::from("ParityHolds"),

			Ok: Output.Parity_Holds,

			Detail: format!(
				"passed={}/{}",
				Output.Parity_Passed, Output.Parity_Total
			),
		},
		Invariant {
			ID: String::from("ConformanceHolds"),

			Ok: Output.Conformance_Holds,

			Detail: format!("rows={}", Output.Conformance_Count),
		},
		Invariant {
			ID: String::from("CertificateHolds"),

			Ok: Output.Certificate_Holds,

			Detail: format!("certificates={}", Output.Certificate_Count),
		},
		Invariant {
			ID: String::from("ExplicitResidualGap"),

			Ok: Output.Exact || Output.Residual_Gaps > 0,

			Detail: format!(
				"exact={} residualGaps={}",
				Output.Exact, Output.Residual_Gaps
			),
		},
	];

	let mut Metadata: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	Metadata.insert(
		String::from("DescriptorID"),
		serde_json::json!(Output.Descriptor_ID),
	);

	Metadata.insert(String::from("Exact"), serde_json::json!(Output.Exact));

	Metadata.insert(
		String::from("ResidualGaps"),
		serde_json::json!(Output.Residual_Gaps),
	);

	Metadata.insert(
		String::from("VerificationPending"),
		serde_json::json!(!Output.Exact),
	);

	Metadata
		.insert(String::from("Problems"), serde_json::json!(Output.Problems));

	Certificate.Metadata = Metadata;
}
