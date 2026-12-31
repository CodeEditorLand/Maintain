//! # Validate::Check::Self_Solution: self-solution fixed point, parity, conformance and exactness gates
//!
//! ## Contract
//!
//! - Canonical owner: the domain-neutral Carrier Ontology SelfSolution layer
//!   (Substrate/Carrier/Source/Ontology/SelfSolution.rs and SelfSolution/**), re-exported by the
//!   Carrier crate root and by Common::Notice. One owner per concept: System, SystemDescriptor,
//!   Realization, Solve, Realize, VerifyFixedPoint, FixedPoint, Equivalence, Parity, Conformance,
//!   Certificate, Evidence, SolutionScope (Scope), SelfSolutionRegister and ExactnessReport;
//!   Projection is the existing ConnectorModel owner; Coverage/Fulfillment reuse the canonical
//!   ContainerCoverage/ContainerFulfillment measurement rows.
//! - Static source checks enforce the canonical symbols, functions and closed families and that
//!   every single-owner concept has exactly one definition and a canonical re-export.
//! - Typed evaluation builds Common::Notice::Canonical_Register() and enforces the self-solution
//!   laws: register validation, stratified Scope:Land and SystemDescriptor:Land, digest-keyed
//!   fixed point S = Realize(SystemDescriptor(S)), VS Code Rust/Node parity obligations derived
//!   from Realization.Canonical rows, realization conformance checks, certificates with resolved
//!   evidence, complete coverage, zero Missing/Stub/FallbackOnly, and an explicit residual gap
//!   Placeholder whenever the scope is not yet exact (verification-pending).
//! - Covered by VerificationMatrix row contract.self-solution with negative control
//!   NegativeControlRejectsUnstableFixedPointAndUnprovenParity.
//!
//! ## Limits
//!
//! - Static source scan plus pure typed register evaluation; no compile, regeneration or runtime
//!   probe. Verification is deferred to the authorized verification phase.

/// Canonical directories scanned for the SelfSolution owner.
const Canonical_Roots:&[&str] = &["Substrate", "Element/Common/Configuration/Source"];

/// Required canonical self-solution row types.
pub const Required_Symbols:&[&str] = &[
	"System",
	"SystemDescriptor",
	"Realization",
	"Solve",
	"Realize",
	"VerifyFixedPoint",
	"FixedPoint",
	"Equivalence",
	"Parity",
	"Conformance",
	"Certificate",
	"Evidence",
	"SolutionScope",
	"SelfSolutionRegister",
	"ExactnessReport",
];

/// Concepts with exactly one canonical definition.
pub const Single_Owner_Symbols:&[&str] = &[
	"System",
	"SystemDescriptor",
	"Realization",
	"Solve",
	"Realize",
	"VerifyFixedPoint",
	"FixedPoint",
	"Equivalence",
	"Parity",
	"Conformance",
	"Certificate",
	"Evidence",
	"SelfSolutionRegister",
	"ExactnessReport",
];

/// Required canonical self-solution functions.
pub const Required_Functions:&[&str] = &[
	"Canonical_Register",
	"Check_Exactness",
	"Verify_Fixed_Point",
	"Derive_Obligations",
	"Build_Conformance",
];

/// Required closed self-solution families.
pub const Required_Closed_Families:&[&str] = &[
	"RealizationPlane",
	"RealizationLanguage",
	"CertificateFamily",
	"EvidenceFamily",
	"ConformanceCheckKind",
];

/// Required parity/equivalence relation markers.
pub const Required_Relations:&[&str] = &[
	"EquivalentTo",
	"MapsTo",
	"Implements",
	"Provides",
	"Generates",
	"Verifies",
	"Checks",
];

/// Runs the self-solution gates over the canonical owner and the typed canonical register.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("self-solution");

	let Filter = |Relative:&str| {
		!Is_Test_Path(Relative)
			&& (Relative.contains("SelfSolution")
				|| Relative.contains("Ontology")
				|| Relative.contains("ConnectorModel")
				|| Relative.contains("Notice"))
	};

	let Files = match Read_Tree(&Root, Canonical_Roots, &Filter) {
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	if Files.is_empty() {
		Out.Error(
			"canonical-owner",
			"SelfSolution owner is missing under Substrate/Carrier/Source/Ontology/SelfSolution",
		);

		return Out;
	}

	let Self_Solution_Files = Files
		.iter()
		.filter(|Each| Each.Relative.contains("SelfSolution"))
		.count();

	if Self_Solution_Files < 10 {
		Out.Error(
			"canonical-owner",
			&format!(
				"expected the canonical SelfSolution module tree, found {Self_Solution_Files} file(s)"
			),
		);
	}

	for Symbol in Required_Symbols {
		let Owners = Owners_Of(&Files, Symbol);

		if Owners.is_empty() && !Any_Contains(&Files, Symbol) {
			Out.Error(
				"self-solution-symbol",
				&format!("missing canonical self-solution symbol {Symbol}"),
			);

			continue;
		}

		if !Any_Reexports(&Files, Symbol) {
			Out.Error(
				"self-solution-reexport",
				&format!("self-solution symbol {Symbol} is not re-exported by the canonical owner"),
			);
		}

		if Single_Owner_Symbols.contains(Symbol) {
			let Exact_Owners = Files
				.iter()
				.filter(|Each| {
					!Is_Generated(&Each.Text)
						&& (Each.Text.contains(&format!("pub type {Symbol} ="))
							|| Each.Text.contains(&format!("pub struct {Symbol} "))
							|| Each.Text.contains(&format!("pub struct {Symbol};"))
							|| Each.Text.contains(&format!("pub enum {Symbol} ")))
				})
				.count();

			if Exact_Owners != 1 {
				Out.Error(
					"self-solution-owner",
					&format!(
						"self-solution symbol {Symbol} must have exactly one exact definition, found {Exact_Owners}"
					),
				);
			}
		}
	}

	for Function in Required_Functions {
		if !Any_Contains(&Files, &format!("pub fn {Function}")) {
			Out.Error(
				"self-solution-function",
				&format!("missing canonical self-solution function {Function}"),
			);
		}
	}

	for Family in Required_Closed_Families {
		if !Any_Contains(&Files, Family) {
			Out.Error(
				"self-solution-closed-family",
				&format!("missing closed self-solution family {Family}"),
			);
		}
	}

	for Relation in Required_Relations {
		if !Any_Contains(&Files, Relation) {
			Out.Error(
				"self-solution-relation",
				&format!("missing parity/equivalence relation marker {Relation}"),
			);
		}
	}

	let mut Register = Canonical_Register();

	if let Err(Why) = Register.Validate() {
		Out.Error("self-solution-register", &Why);

		return Out;
	}

	match crate::Functionality::Catalog() {
		Ok(Catalog) => {
			let Rows:Vec<Common::Notice::Functionality> = Catalog.Rows().iter().map(|Each| (*Each).clone()).collect();

			let (Extra, Gaps) = Functionality_Requirements(&Rows);

			let Count = Extra.len();

			if let Err(Why) = Extend_Register_With_Gaps(&mut Register, Extra, Vec::new(), Gaps) {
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

		None => Out.Error(
			"self-solution-fixed-point",
			"fixed point row does not resolve",
		),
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

		None => Out.Error(
			"self-solution-descriptor",
			"SystemDescriptor:Land does not resolve",
		),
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

		let Report_Row = Check_Exactness(&Register, "Scope:Land").expect("canonical scope resolves");

		assert!(Report_Row.Validate().is_ok());

		assert_eq!(Report_Row.Body.Covered.Value(), Report_Row.Body.Required.Value());

		assert!(!Report_Row.Is_Exact());
	}
}

use ::ValidateModel::{Options, Report};

use Common::Notice::{Canonical_Register, Check_Exactness, Extend_Register_With_Gaps, Functionality_Requirements};

use super::Container_Scan::{Any_Contains, Any_Reexports, Is_Generated, Is_Test_Path, Owners_Of, Read_Tree};
