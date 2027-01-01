//! # Gate::Check::Surface::Self_Solution_Check: self-solution fixed point, parity, conformance and exactness gate
//!
//! ## Contract
//!
//! - Fn evaluates the canonical Carrier Ontology SelfSolution register through
//!   Common::Notice: register validation, Scope:Land exactness, complete
//!   coverage, zero Missing/Stub/FallbackOnly, digest-keyed fixed point, VS
//!   Code Rust/Node parity, realization conformance, certificates with resolved
//!   evidence and an explicit residual gap Placeholder whenever the scope is
//!   not yet exact. Any violated law fails closed with a self-solution
//!   diagnostic.
//!
//! ## Limits
//!
//! - Read-only pure evaluation over the canonical register; no writes, no
//!   regeneration and no runtime probe. Verification is deferred to the
//!   authorized verification phase.

/// Runs the self-solution fixed-point/parity/conformance/exactness gate.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let _ = LandRoot;

	let mut Register = Common::Notice::Canonical_Register();

	Register
		.Validate()
		.map_err(|Why| format!("self-solution register: {Why}"))?;

	match crate::Functionality::Catalog() {
		Ok(Catalog) => {
			let Rows: Vec<Common::Notice::Functionality> =
				Catalog.Rows().iter().map(|Each| (*Each).clone()).collect();

			let (Extra, Gaps) =
				Common::Notice::Functionality_Requirements(&Rows);

			Common::Notice::Extend_Register_With_Gaps(
				&mut Register,
				Extra,
				Vec::new(),
				Gaps,
			)
			.map_err(|Why| {
				format!("self-solution functionality extension: {Why}")
			})?;
		},

		Err(Why) => {
			return Err(format!("self-solution functionality catalog: {Why}"));
		},
	}

	let Report = Common::Notice::Check_Exactness(&Register, "Scope:Land")
		.map_err(|Why| format!("self-solution exactness: {Why}"))?;

	Report.Validate().map_err(|Why| format!("self-solution report: {Why}"))?;

	if Report.Body.Covered.Value() != Report.Body.Required.Value() {
		return Err(format!(
			"self-solution coverage {}/{} is not complete",
			Report.Body.Covered.Value(),
			Report.Body.Required.Value()
		));
	}

	if Report.Body.Missing.Value() > 0
		|| Report.Body.Stub.Value() > 0
		|| Report.Body.FallbackOnly.Value() > 0
	{
		return Err(format!(
			"self-solution target scope holds {} Missing, {} Stub and {} FallbackOnly Container(s)",
			Report.Body.Missing.Value(),
			Report.Body.Stub.Value(),
			Report.Body.FallbackOnly.Value()
		));
	}

	match Register.Body.FixedPoints.values().next() {
		Some(Row) => {
			if !Row.Body.Equivalent || !Row.Digest_Equal() {
				return Err(String::from(
					"self-solution fixed point S = Realize(SystemDescriptor(S)) is not equivalent",
				));
			}

			if !Row.Body.Stable && Row.Body.ResidualGaps.Value() == 0 {
				return Err(String::from(
					"self-solution fixed point is not stable without an explicit residual gap Placeholder",
				));
			}
		},

		None => {
			return Err(String::from(
				"self-solution fixed point row does not resolve",
			));
		},
	}

	if !Report.Body.ParityHolds {
		return Err(String::from(
			"self-solution VS Code Rust/Node parity obligations do not all hold",
		));
	}

	if !Report.Body.ConformanceHolds {
		return Err(String::from(
			"self-solution realization conformance rows do not all hold",
		));
	}

	if !Report.Body.CertificateHolds {
		return Err(String::from(
			"self-solution certificates do not all hold with resolved evidence",
		));
	}

	if !Report.Is_Exact() && Report.Body.ResidualGaps.Value() == 0 {
		return Err(String::from(
			"self-solution scope is inexact without an explicit residual gap Placeholder",
		));
	}

	Ok(())
}
