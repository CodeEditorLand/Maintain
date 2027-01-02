//! # Registry::Drift::Compare_Artifact: compare one declared artifact row against the ledger
//!
//! ## Contract
//!
//! - `Fn(Findings, Recorded, Expected, Row_ID)`: compares every artifact field
//!   and emits `LedgerRowDrift` when the published row differs.
//!
//! ## Limits
//!
//! - Comparison only; expected rows stay `GeneratorRegistry::Artifact::Other_Artifacts::Fn`.

pub(crate) fn Fn(
	Findings: &mut Vec<Finding>,

	Recorded: &crate::Registry::Ledger::Artifact::LedgerArtifactRow,

	Expected: &Ledger_Row,

	Row_ID: &'static str,
) {
	for (Field, Expected_Value, Actual_Value) in [
		("ID", Expected.ID.to_string(), Recorded.ID.clone()),
		("Domain", Expected.Domain.to_string(), Recorded.Domain.clone()),
		("Producer", Expected.Producer.to_string(), Recorded.Producer.clone()),
		("Source", Expected.Source.to_string(), Recorded.Source.clone()),
		("Version", Expected.Version.to_string(), Recorded.Version.clone()),
		("Schema", Expected.Schema.to_string(), Recorded.Schema.clone()),
		(
			"Certificate",
			Expected.Certificate.to_string(),
			Recorded.Certificate.clone(),
		),
		(
			"CertificatePolicy",
			Expected.Certificate_Policy.to_string(),
			Recorded.CertificatePolicy.clone(),
		),
		("Regen", Expected.Regen.to_string(), Recorded.Regen.clone()),
		("Policy", Expected.Policy.to_string(), Recorded.Policy.clone()),
		("Gate", Expected.Gate.to_string(), Recorded.Gate.clone()),
		("Inputs", Expected.Inputs.join(", "), Recorded.Inputs.join(", ")),
		("Outputs", Expected.Outputs.join(", "), Recorded.Outputs.join(", ")),
		(
			"Renderers",
			Expected.Renderers.join(", "),
			Recorded.Renderers.join(", "),
		),
		(
			"Mechanism",
			Expected.Mechanism.Label().to_string(),
			Recorded.Mechanism.clone(),
		),
		(
			"Language",
			Expected.Language.Label().to_string(),
			Recorded.Language.clone(),
		),
	] {
		if Actual_Value != Expected_Value {
			Push::Fn(
				Findings,
				"LedgerRowDrift",
				format!(
					"row `{Row_ID}` field `{Field}`: registry `{Expected_Value}` != ledger `{Actual_Value}`"
				),
				Some(Row_ID),
			);
		}
	}
}

use Hosted::Derivation::Finding;
use ::GeneratorRegistry::Ledger::Ledger_Row::Struct as Ledger_Row;

use super::Push;
