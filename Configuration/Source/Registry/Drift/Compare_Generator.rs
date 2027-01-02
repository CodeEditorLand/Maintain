//! # Registry::Drift::Compare_Generator: compare one generator row against the ledger
//!
//! ## Contract
//!
//! - `Fn(Findings, Recorded, Expected, Row_ID)`: compares every generator field
//!   and emits `LedgerRowDrift` when the published row differs.
//!
//! ## Limits
//!
//! - Comparison only; the expected table stays `GeneratorRegistry::Generator::Generators::Fn`.

pub(crate) fn Fn(
	Findings: &mut Vec<Finding>,

	Recorded: &crate::Registry::Ledger::Row::LedgerRowRow,

	Expected: &Generator,

	Row_ID: &'static str,
) {
	for (Field, Expected_Value, Actual_Value) in [
		("ID", Expected.ID.to_string(), Recorded.ID.clone()),
		("Owner", Expected.Owner.to_string(), Recorded.Owner.clone()),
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
		("Status", Expected.Status.to_string(), Recorded.Status.clone()),
		("Model", Expected.Model.to_string(), Recorded.Model.clone()),
		("Inputs", Expected.Inputs.join(", "), Recorded.Inputs.join(", ")),
		("Outputs", Expected.Outputs.join(", "), Recorded.Outputs.join(", ")),
		("Renderer", Expected.Renderer.to_string(), Recorded.Renderer.clone()),
		("Effect", Expected.Effect.to_string(), Recorded.Effect.clone()),
		("Gate", Expected.Gate.to_string(), Recorded.Gate.clone()),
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
use ::GeneratorRegistry::Generator::Struct as Generator;

use super::Push;
