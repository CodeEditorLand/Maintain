//! # Query::Demand::Evaluation::Refused: serialise a refusal so the tracked function can carry it

/// Serialise a refusal so the tracked function can carry it.
pub(in crate::Demand) fn Fn(Reason:String) -> String {

	M!(Take_Ok_Or(
		serde_json::to_string(&Lowered::Refused(Reason)),

		It,

		Cause,

		format!("{{\"Refused\":\"{}\"}}", Cause)
	))
}

use super::Lowered::EvaluationLowered as Lowered;
