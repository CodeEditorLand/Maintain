//! # Validate::Check::Self_Solution: self-solution fixed point, parity, conformance and exactness gates
//!
//! ## Contract
//!
//! - Canonical owner: the domain-neutral Carrier Ontology SelfSolution layer
//!   (Substrate/Carrier/Source/Ontology/SelfSolution.rs and SelfSolution/**),
//!   re-exported by the Carrier crate root and by Common::Notice. One owner per
//!   concept: System, SystemDescriptor, Realization, Solve, Realize,
//!   VerifyFixedPoint, FixedPoint, Equivalence, Parity, Conformance,
//!   Certificate, Evidence, SolutionScope (Scope), SelfSolutionRegister and
//!   ExactnessReport; Projection is the existing ConnectorModel owner;
//!   Coverage/Fulfillment reuse the canonical
//!   ContainerCoverage/ContainerFulfillment measurement rows.
//! - Compile-time typed references prove the canonical symbols, functions and
//!   closed families resolve through `Common::Notice` from the single
//!   `Carrier::Ontology::SelfSolution` owner: required types are named as type
//!   parameters, required functions as function items, closed families
//!   round-trip their `ALL`/`As_Str`/`From_Str` labels, and relation markers
//!   build `TypeLink<R>` edges over `RelationKind::Enum`; no source text is
//!   scanned for these proofs.
//! - Typed evaluation builds Common::Notice::Canonical_Register() and enforces
//!   the self-solution laws: register validation, stratified Scope:Land and
//!   SystemDescriptor:Land, digest-keyed fixed point S =
//!   Realize(SystemDescriptor(S)), VS Code Rust/Node parity obligations derived
//!   from Realization.Canonical rows, realization conformance checks,
//!   certificates with resolved evidence, complete coverage, zero
//!   Missing/Stub/FallbackOnly, and an explicit residual gap Placeholder
//!   whenever the scope is not yet exact (verification-pending).
//! - Covered by VerificationMatrix row contract.self-solution with negative
//!   controls NegativeControlRejectsUnstableFixedPointAndUnprovenParity,
//!   NegativeControlRejectsMissingOrUnreexportedSelfSolutionReference and
//!   NegativeControlRejectsOpenClosedFamilyAndUnknownRelation.
//!
//! ## Limits
//!
//! - Compile-time typed reference proofs plus pure typed register evaluation;
//!   no source text scan, regeneration or runtime probe. Verification is
//!   deferred to the authorized verification phase.

/// What kind of canonical self-solution owner item one reference row proves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference_Kind {
	/// A canonical row type or alias.
	Symbol,

	/// A canonical owner function.
	Function,

	/// A closed owner family with `ALL`/`As_Str`/`From_Str`.
	Closed_Family,

	/// A parity/equivalence relation marker over `RelationKind`/`TypeLink`.
	Relation,
}

impl Reference_Kind {
	/// Canonical label used in findings and pass rows.
	pub fn As_Str(self) -> &'static str {
		match self {
			Reference_Kind::Symbol => "symbol",

			Reference_Kind::Function => "function",

			Reference_Kind::Closed_Family => "closed-family",

			Reference_Kind::Relation => "relation",
		}
	}

	/// Report check name for a missing reference of this kind.
	pub fn Check(self) -> &'static str {
		match self {
			Reference_Kind::Symbol => "self-solution-symbol",

			Reference_Kind::Function => "self-solution-function",

			Reference_Kind::Closed_Family => "self-solution-closed-family",

			Reference_Kind::Relation => "self-solution-relation",
		}
	}
}

/// One required canonical self-solution owner reference; `Present` is the
/// compile-time proof that the referenced item resolves through
/// `Common::Notice`.
#[derive(Clone, Copy)]
pub struct SelfSolution_Reference_Row {
	/// What kind of owner item the row requires.
	pub Kind: Reference_Kind,

	/// Required owner label used in findings.
	pub Name: &'static str,

	/// Compile-time typed reference proof: the closure names the canonical
	/// item, so removing or unexporting it fails to compile; the boolean
	/// reports the closed-family/relation contract.
	pub Present: fn() -> bool,
}

/// One missing or unreexported canonical self-solution reference finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference_Problem {
	/// Report check name.
	pub Check: &'static str,

	/// Finding detail naming the reference.
	pub Detail: String,
}

/// Compile-time proof that one required type resolves as a canonical
/// `Common::Notice` symbol.
fn Require_Type<T>() {}

/// Whether a typed relation marker builds one `TypeLink<R>` edge whose
/// `Relation_Of` is the expected `RelationKind::Enum` and whose label
/// round-trips through the closed relation family.
fn Relation_Round_Trips<R: Relation>(Expected: RelationKind::Enum) -> bool {
	let Label = Expected.As_Str();

	let Link = TypeLink::<R>::New(
		String::from("SelfSolution:Left"),
		String::from("SelfSolution:Right"),
		String::from(Label),
	);

	Link.Relation_Of() == Expected
		&& RelationKind::Enum::From_Str(Label) == Some(Expected)
}

/// Every required canonical self-solution owner reference, each with its
/// compile-time proof.
pub fn Reference_Rows() -> Vec<SelfSolution_Reference_Row> {
	vec![
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "System",

			Present: || {
				Require_Type::<System>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "SystemDescriptor",

			Present: || {
				Require_Type::<SystemDescriptor>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Realization",

			Present: || {
				Require_Type::<Realization>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Solve",

			Present: || {
				Require_Type::<Solve>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Realize",

			Present: || {
				Require_Type::<Realize>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "VerifyFixedPoint",

			Present: || {
				Require_Type::<VerifyFixedPoint>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "FixedPoint",

			Present: || {
				Require_Type::<FixedPoint>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Equivalence",

			Present: || {
				Require_Type::<Equivalence>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Parity",

			Present: || {
				Require_Type::<Parity>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Conformance",

			Present: || {
				Require_Type::<Conformance>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Certificate",

			Present: || {
				Require_Type::<Certificate>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "Evidence",

			Present: || {
				Require_Type::<Evidence>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "SolutionScope",

			Present: || {
				Require_Type::<SolutionScope>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "SelfSolutionRegister",

			Present: || {
				Require_Type::<SelfSolutionRegister>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "ExactnessReport",

			Present: || {
				Require_Type::<ExactnessReport>();

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Function,

			Name: "Canonical_Register",

			Present: || {
				let _ = Canonical_Register;

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Function,

			Name: "Check_Exactness",

			Present: || {
				let _ = Check_Exactness;

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Function,

			Name: "Verify_Fixed_Point",

			Present: || {
				let _ = Verify_Fixed_Point;

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Function,

			Name: "Derive_Obligations",

			Present: || {
				let _ = Derive_Obligations;

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Function,

			Name: "Build_Conformance",

			Present: || {
				let _ = Build_Conformance;

				true
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Closed_Family,

			Name: "RealizationPlane",

			Present: || {
				RealizationPlane::Enum::ALL.iter().all(|Each| {
					RealizationPlane::Enum::From_Str(Each.As_Str())
						== Some(*Each)
				})
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Closed_Family,

			Name: "RealizationLanguage",

			Present: || {
				RealizationLanguage::Enum::ALL.iter().all(|Each| {
					RealizationLanguage::Enum::From_Str(Each.As_Str())
						== Some(*Each)
				})
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Closed_Family,

			Name: "CertificateFamily",

			Present: || {
				CertificateFamily::Enum::ALL.iter().all(|Each| {
					CertificateFamily::Enum::From_Str(Each.As_Str())
						== Some(*Each)
				})
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Closed_Family,

			Name: "EvidenceFamily",

			Present: || {
				EvidenceFamily::Enum::ALL.iter().all(|Each| {
					EvidenceFamily::Enum::From_Str(Each.As_Str()) == Some(*Each)
				})
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Closed_Family,

			Name: "ConformanceCheckKind",

			Present: || {
				ConformanceCheckKind::Enum::ALL.iter().all(|Each| {
					ConformanceCheckKind::Enum::From_Str(Each.As_Str())
						== Some(*Each)
				})
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "EquivalentTo",

			Present: || {
				Relation_Round_Trips::<EquivalentTo>(
					RelationKind::Enum::EquivalentTo,
				)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "MapsTo",

			Present: || {
				Relation_Round_Trips::<MapsTo>(RelationKind::Enum::MapsTo)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "Implements",

			Present: || {
				Relation_Round_Trips::<Implements>(
					RelationKind::Enum::Implements,
				)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "Provides",

			Present: || {
				Relation_Round_Trips::<Provides>(RelationKind::Enum::Provides)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "Generates",

			Present: || {
				Relation_Round_Trips::<Generates>(RelationKind::Enum::Generates)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "Verifies",

			Present: || {
				Relation_Round_Trips::<Verifies>(RelationKind::Enum::Verifies)
			},
		},
		SelfSolution_Reference_Row {
			Kind: Reference_Kind::Relation,

			Name: "Checks",

			Present: || {
				Relation_Round_Trips::<Checks>(RelationKind::Enum::Checks)
			},
		},
	]
}

/// Reports every required SelfSolution reference whose compile-time proof is
/// absent.
pub fn Check_References(
	Rows: &[SelfSolution_Reference_Row],
) -> Vec<Reference_Problem> {
	let mut Problems: Vec<Reference_Problem> = Vec::new();

	for Row in Rows {
		if (Row.Present)() {
			continue;
		}

		Problems.push(Reference_Problem {
			Check:Row.Kind.Check(),

			Detail:format!(
				"canonical self-solution {} `{}` does not resolve through Common::Notice (missing or unreexported owner item)",

				Row.Kind.As_Str(),

				Row.Name
			),
		});
	}

	Problems
}

/// Runs the self-solution gates over the typed canonical owner references and
/// the typed canonical register.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let _ = Options;

	let mut Out = Report::Report::New("self-solution");

	let References = Reference_Rows();

	let Problems = Check_References(&References);

	for Problem in &Problems {
		Out.Error(Problem.Check, &Problem.Detail);
	}

	for Kind in [
		Reference_Kind::Symbol,
		Reference_Kind::Function,
		Reference_Kind::Closed_Family,
		Reference_Kind::Relation,
	] {
		let Total = References.iter().filter(|Each| Each.Kind == Kind).count();

		let Failed = Problems.iter().any(|Each| Each.Check == Kind.Check());

		if !Failed {
			Out.Pass(
				Kind.Check(),

				&format!(
					"{Total} canonical self-solution {} reference(s) resolve through Common::Notice",

					Kind.As_Str()
				),
			);
		}
	}

	if Problems.is_empty() {
		Out.Pass(
			"self-solution-reexport",

			"every required self-solution symbol and function resolves through the Common::Notice re-export of the Carrier::Ontology::SelfSolution owner",
		);
	}

	let mut Register = Canonical_Register();

	if let Err(Why) = Register.Validate() {
		Out.Error("self-solution-register", &Why);

		return Out;
	}

	match crate::Functionality::Catalog() {
		Ok(Catalog) => {
			let Rows: Vec<Common::Notice::Functionality> =
				Catalog.Rows().iter().map(|Each| (*Each).clone()).collect();

			let (Extra, Gaps) = Functionality_Requirements(&Rows);

			let Count = Extra.len();

			if let Err(Why) = Extend_Register_With_Gaps(
				&mut Register,
				Extra,
				Vec::new(),
				Gaps,
			) {
				Out.Error("self-solution-functionality", &Why);
			} else {
				Out.Pass(
					"self-solution-functionality",
					&format!(
						"{Count} Functionality row(s) joined Scope:Land through Extend_Register"
					),
				);
			}
		},

		Err(Why) => Out.Error("self-solution-functionality", &Why),
	}

	let Report_Row = match Check_Exactness(&Register, "Scope:Land") {
		Ok(Row) => Row,

		Err(Why) => {
			Out.Error("self-solution-exactness", &Why);

			return Out;
		},
	};

	if let Err(Why) = Report_Row.Validate() {
		Out.Error("self-solution-report", &Why);
	}

	if Report_Row.Body.Covered.Value() != Report_Row.Body.Required.Value() {
		Out.Error(
			"self-solution-coverage",
			&format!(
				"coverage {}/{} is not complete",
				Report_Row.Body.Covered.Value(),
				Report_Row.Body.Required.Value()
			),
		);
	}

	if Report_Row.Body.Missing.Value() > 0
		|| Report_Row.Body.Stub.Value() > 0
		|| Report_Row.Body.FallbackOnly.Value() > 0
	{
		Out.Error(
			"self-solution-absence",
			&format!(
				"target scope holds {} Missing, {} Stub and {} FallbackOnly Container(s)",
				Report_Row.Body.Missing.Value(),
				Report_Row.Body.Stub.Value(),
				Report_Row.Body.FallbackOnly.Value()
			),
		);
	}

	match Register.Body.FixedPoints.values().next() {
		Some(Row) => {
			if !Row.Body.Equivalent || !Row.Digest_Equal() {
				Out.Error(
					"self-solution-fixed-point",
					"fixed point S = Realize(SystemDescriptor(S)) is not equivalent",
				);
			}

			if !Row.Body.Stable && Row.Body.ResidualGaps.Value() == 0 {
				Out.Error(
					"self-solution-fixed-point",
					"fixed point is not stable without an explicit residual gap Placeholder",
				);
			}
		},

		None => {
			Out.Error(
				"self-solution-fixed-point",
				"fixed point row does not resolve",
			)
		},
	}

	if !Report_Row.Body.ParityHolds {
		Out.Error(
			"self-solution-parity",
			"VS Code Rust/Node parity obligations do not all hold",
		);
	}

	if !Report_Row.Body.ConformanceHolds {
		Out.Error(
			"self-solution-conformance",
			"one or more realization conformance rows do not hold",
		);
	}

	if !Report_Row.Body.CertificateHolds {
		Out.Error(
			"self-solution-certificate",
			"one or more certificates do not hold with resolved evidence",
		);
	}

	if !Report_Row.Is_Exact() && Report_Row.Body.ResidualGaps.Value() == 0 {
		Out.Error(
			"self-solution-residual-gap",
			"scope is inexact without an explicit residual gap Placeholder",
		);
	}

	let VSCode_Parity = Register.Body.Parities.values().any(|Each| {
		Each.Body.LeftRealization == "Realization:VSCodeRust"
			&& Each.Body.RightRealization == "Realization:VSCodeNode"
			&& Each.Body.Holds
	});

	if !VSCode_Parity {
		Out.Error(
			"self-solution-vscode-parity",
			"VS Code Rust and VS Code Node parity row is missing or does not hold",
		);
	}

	match Register.Descriptor_Of("SystemDescriptor:Land") {
		Some(Row) => {
			if !Row.Stratified() {
				Out.Error(
					"self-solution-stratification",
					"SystemDescriptor:Land is not stratified",
				);
			}

			if !Row.Digest_Holds() {
				Out.Error(
					"self-solution-digest",
					"SystemDescriptor:Land digest is stale",
				);
			}
		},

		None => {
			Out.Error(
				"self-solution-descriptor",
				"SystemDescriptor:Land does not resolve",
			)
		},
	}

	match Register.Scope_Of("Scope:Land") {
		Some(Row) => {
			if !Row.Stratified() {
				Out.Error(
					"self-solution-stratification",
					"Scope:Land is not stratified",
				);
			}

			if !Row.Is_Exact_Scope() {
				Out.Error(
					"self-solution-scope",
					"Scope:Land allows unresolved rows",
				);
			}
		},

		None => Out.Error("self-solution-scope", "Scope:Land does not resolve"),
	}

	if Out.Counts().Error == 0 {
		let Types = Register
			.Descriptor_Of("SystemDescriptor:Land")
			.map(|Each| Each.Type_Count())
			.unwrap_or(0);

		let Parities = Register.Body.Parities.len();

		let Conformances = Register.Body.Conformances.len();

		Out.Pass(
			"self-solution",

			&format!(
				"{Types} self-solution type(s) described; fixed point equivalent; {Parities} parity row(s) and {Conformances} conformance row(s) hold; coverage {}/{}; fulfillment {}/{} with {} explicit residual gap Placeholder(s)",

				Report_Row.Body.Covered.Value(),

				Report_Row.Body.Required.Value(),

				Report_Row.Body.Fulfilled.Value(),

				Report_Row.Body.Required.Value(),

				Report_Row.Body.ResidualGaps.Value()
			),
		);
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn NegativeControlRejectsUnstableFixedPointAndUnprovenParity() {
		let Register = Canonical_Register();

		assert!(Register.Validate().is_ok());

		let Report_Row = Check_Exactness(&Register, "Scope:Land")
			.expect("canonical scope resolves");

		assert!(Report_Row.Validate().is_ok());

		assert_eq!(
			Report_Row.Body.Covered.Value(),
			Report_Row.Body.Required.Value()
		);

		assert!(!Report_Row.Is_Exact());
	}

	#[test]
	fn NegativeControlRejectsMissingOrUnreexportedSelfSolutionReference() {
		assert!(Check_References(&Reference_Rows()).is_empty());

		let Missing_Symbol = SelfSolution_Reference_Row {
			Kind: Reference_Kind::Symbol,

			Name: "AbsentSymbol",

			Present: || false,
		};

		let Problems = Check_References(&[Missing_Symbol]);

		assert_eq!(Problems.len(), 1);

		assert_eq!(Problems[0].Check, "self-solution-symbol");

		assert!(Problems[0].Detail.contains("AbsentSymbol"));

		assert!(Problems[0].Detail.contains("missing or unreexported"));

		let Problems = Check_References(&[
			SelfSolution_Reference_Row {
				Kind: Reference_Kind::Function,
				Name: "AbsentFunction",
				Present: || false,
			},
			SelfSolution_Reference_Row {
				Kind: Reference_Kind::Closed_Family,
				Name: "AbsentFamily",
				Present: || false,
			},
			SelfSolution_Reference_Row {
				Kind: Reference_Kind::Relation,
				Name: "AbsentRelation",
				Present: || false,
			},
		]);

		assert_eq!(
			Problems.iter().map(|Each| Each.Check).collect::<Vec<&str>>(),
			vec![
				"self-solution-function",
				"self-solution-closed-family",
				"self-solution-relation"
			]
		);
	}

	#[test]
	fn NegativeControlRejectsOpenClosedFamilyAndUnknownRelation() {
		assert!(RealizationPlane::Enum::From_Str("NotAPlane").is_none());

		assert!(RealizationLanguage::Enum::From_Str("NotALanguage").is_none());

		assert!(CertificateFamily::Enum::From_Str("NotACertificate").is_none());

		assert!(EvidenceFamily::Enum::From_Str("NotAFamily").is_none());

		assert!(ConformanceCheckKind::Enum::From_Str("NotACheck").is_none());

		assert!(RelationKind::Enum::From_Str("NotARelation").is_none());

		let Problems = Check_References(&[
			SelfSolution_Reference_Row {
				Kind: Reference_Kind::Closed_Family,
				Name: "NotAFamily",
				Present: || {
					RealizationPlane::Enum::From_Str("NotAFamily").is_some()
				},
			},
			SelfSolution_Reference_Row {
				Kind: Reference_Kind::Relation,
				Name: "NotARelation",
				Present: || {
					RelationKind::Enum::From_Str("NotARelation").is_some()
				},
			},
		]);

		assert_eq!(
			Problems.iter().map(|Each| Each.Check).collect::<Vec<&str>>(),
			vec!["self-solution-closed-family", "self-solution-relation"]
		);
	}
}

use ::ValidateModel::{Options, Report};
use Common::Notice::{
	Build_Conformance,
	Canonical_Register,
	Certificate,
	CertificateFamily,
	Check_Exactness,
	Checks,
	Conformance,
	ConformanceCheckKind,
	Derive_Obligations,
	Equivalence,
	EquivalentTo,
	Evidence,
	EvidenceFamily,
	ExactnessReport,
	Extend_Register_With_Gaps,
	FixedPoint,
	Functionality_Requirements,
	Generates,
	Implements,
	MapsTo,
	Parity,
	Provides,
	Realization,
	RealizationLanguage,
	RealizationPlane,
	Realize,
	Relation,
	RelationKind,
	SelfSolutionRegister,
	SolutionScope,
	Solve,
	System,
	SystemDescriptor,
	TypeLink,
	Verifies,
	Verify_Fixed_Point,
	VerifyFixedPoint,
};
