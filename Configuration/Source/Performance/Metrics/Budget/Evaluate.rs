//! # Performance::Metrics::Budget::Evaluate: evaluate every budget row against a baseline report
//!
//! ## Contract
//!
//! - `Fn(&Report, &Baseline) -> Vec<Result_Row::Struct>`: compares each measured
//!   value with the baseline through `Hosted::Stage::Budget::Policy::Evaluate`
//!   (single paired value, one sample each); absent baseline or measured values
//!   yield `Evaluation: None`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Evaluate every budget row against a baseline report.
pub fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> Vec<Result_Row> {
	let Measured = Measure(Report);

	let Base = Measure(Baseline);

	let mut Out: Vec<Result_Row> = Vec::new();

	for Row in Rows() {
		let Base_Value = Base.get(Row.ID).copied();

		let Measured_Value = Measured.get(Row.ID).copied();

		let Evaluation = match (Base_Value, Measured_Value) {
			(Some(Base_Value), Some(Measured_Value)) => {
				Some(
					Hosted::Stage::Budget::Policy::New(
						Row.Regression_Basis_Points,
						Row.Improvement_Basis_Points,
						1,
					)
					.Evaluate(Base_Value, Measured_Value),
				)
			},

			_ => None,
		};

		Out.push(Result_Row {
			ID: Row.ID.to_string(),

			Unit: Row.Unit.to_string(),

			Baseline: Base_Value,

			Measured: Measured_Value,

			Evaluation,
		});
	}

	Out
}

use crate::Performance::Metrics::Budget::Measure::Fn as Measure;
use crate::Performance::Metrics::Budget::Result_Row::Struct as Result_Row;
use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
