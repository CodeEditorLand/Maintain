//! # Provenance::Check::Ledger::Coverage_From: classify every non-retired ledger row over an explicit ledger view

/// Classify every non-retired ledger row over an explicit ledger view.
pub fn Fn(
	_Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<Coverage, String> {
	let mut Report = Coverage::default();

	let Classify = |ID: &str,

	                Certificate: &str,

	                Certificate_Policy: &str,

	                Gate: &str,

	                Outputs: &[String],

	                Regen: &str,

	                Report: &mut Coverage| {
		let Regen = match Regen.is_empty() {
			true => ::Generator::Provenance::Contract::Regen_Command,

			false => Regen,
		};

		let Expected =
			::Generator::Provenance::Contract::Expected_Certificate_Policy(
				Outputs,
				Certificate,
				Gate,
			);

		if Outputs.is_empty() {
			if Certificate_Policy == "DirectiveOnly" {
				Report.Directive += ContainerCount::One();
			} else {
				Report.Uncovered.push(Finding::New(
					ID,
					Kind::InvalidPolicy,
					"",
					format!(
						"row emits no outputs but CertificatePolicy \
						 `{Certificate_Policy}` is not DirectiveOnly"
					),
					Regen,
				));
			}
		} else if Expected.is_empty() {
			Report.Uncovered.push(Finding::New(
				ID,
				Kind::MissingCoverage,
				"",
				String::from(
					"row emits outputs with neither a canonical certificate \
					 nor a named gate",
				),
				Regen,
			));
		} else if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
			Certificate_Policy,
		) || Certificate_Policy != Expected
		{
			Report.Uncovered.push(Finding::New(
				ID,
				Kind::InvalidPolicy,
				"",
				format!(
					"CertificatePolicy `{Certificate_Policy}` does not match \
					 the declared outputs, certificate and gate (expected \
					 `{Expected}`)"
				),
				Regen,
			));
		} else if Certificate_Policy == "Canonical" {
			Report.Certificate += ContainerCount::One();
		} else {
			Report.Gate += ContainerCount::One();
		}
	};

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Classify(
			&Row.ID,
			&Row.Certificate,
			&Row.CertificatePolicy,
			&Row.Gate,
			&Row.Outputs,
			&Row.Regen,
			&mut Report,
		);
	}

	for Row in &Ledger.Artifacts {
		Classify(
			&Row.ID,
			&Row.Certificate,
			&Row.CertificatePolicy,
			&Row.Gate,
			&Row.Outputs,
			&Row.Regen,
			&mut Report,
		);
	}

	Report.Uncovered.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Report.Uncovered.dedup();

	Ok(Report)
}

use std::path::Path;

use Common::Notice::ContainerCount;

use crate::Provenance::Check::{Coverage, Finding, Kind};
